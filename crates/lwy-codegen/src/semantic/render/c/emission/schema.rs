//! Projection of already validated CodecPlans to the public codec descriptor ABI.
use super::Emitter;
use crate::semantic::{
    codec_plan::*,
    graph::*,
    render::c::{context::*, names},
    validate::*,
};
impl Emitter<'_, '_> {
    pub(super) fn codec(&mut self, plan: &CodecPlan, index: usize) -> Result<(), RenderRejected> {
        for symbol in [
            "lwy_codec_open",
            "lwy_codec_close",
            "lwy_codec_encode",
            "lwy_codec_decode",
        ] {
            self.use_helper(CHelperApi::Codec, symbol)?;
        }
        self.h("#include <lwy-app/codec.h>\n_Static_assert(LWY_CODEC_ABI_REVISION == 1, \"Codec ABI\");\n")?;
        let id = plan.root;
        let base = names::token(&self.ns, &format!("codec.plan:{}:{index}", id.0));
        let bundle = format!("{base}_bundle");
        let ids = crate::semantic::render::c::structure::projection::bindings(
            self.valid,
            plan,
            &mut self.ledger,
        )?;
        self.decl(format_args!("/* Initialize a zeroed bundle; descriptor storage must outlive its codec. */\ntypedef struct {{ lwy_schema_node nodes[{}]; lwy_schema_descriptor schema; lwy_codec *codec; }} {bundle};\n",ids.len()))?;
        let schema = format!("{base}_schema");
        let identity = format!("{base}_identity");
        let encode = format!("{base}_encode");
        let decode = format!("{base}_decode");
        self.decl(format_args!("extern const lwy_codec_identity {identity};\nlwy_json_status {schema}(lwy_json_env *json, {bundle} *bundle, const lwy_codec_factory *factories, size_t count);\nvoid {base}_close(lwy_json_env *json, {bundle} *bundle);\nlwy_json_status {encode}(lwy_json_env *json, const {bundle} *bundle, lwy_value value, lwy_text_buffer *output);\nlwy_json_status {decode}(lwy_json_env *json, const {bundle} *bundle, lwy_text_view input, lwy_value *output);\n"))?;
        let i = &plan.identity;
        let edition = names::text(&i.edition, &mut self.ledger)?;
        let package = names::text(&i.package, &mut self.ledger)?;
        let module = names::text(&i.module, &mut self.ledger)?;
        let root = names::text(&i.root_type, &mut self.ledger)?;
        let profile = match i.profile {
            CodecProfile::LegacyDeclV1 => "LWY_CODEC_LEGACY_DECL_V1",
            CodecProfile::CheckedLegacyV1 => "LWY_CODEC_CHECKED_LEGACY_V1",
            CodecProfile::PortableJsonV1 => "LWY_CODEC_PORTABLE_JSON_V1",
        };
        self.code(format_args!("const lwy_codec_identity {identity}={{.edition={edition},.package={package},.module={module},.root_type={root},.profile={profile},.schema_version={}}};\n",i.schema_version))?;
        for (sid, node) in &plan.schema.definitions {
            self.schema_metadata(&base, *sid, ids[sid], node)?;
        }
        self.code(format_args!("lwy_json_status {schema}(lwy_json_env *json, {bundle} *bundle, const lwy_codec_factory *factories, size_t count) {{\n if(!json || !bundle || bundle->codec)return LWY_JSON_INVALID;\n"))?;
        for (sid, node) in &plan.schema.definitions {
            let ty = self.type_expr(self.layouts.types[&ids[sid]]);
            self.code(format_args!(
                " bundle->nodes[{}]=(lwy_schema_node){{.value_type={ty},",
                sid.0
            ))?;
            self.schema_node(&base, *sid, ids[sid], node, plan)?;
            self.c("};\n")?;
        }
        self.code(format_args!(" bundle->schema=(lwy_schema_descriptor){{{},bundle->nodes,{}}};\n return lwy_codec_open(json,&bundle->schema,{identity},factories,count,&bundle->codec);\n}}\nvoid {base}_close(lwy_json_env *json, {bundle} *bundle) {{ if(bundle)lwy_codec_close(json,&bundle->codec); }}\nlwy_json_status {encode}(lwy_json_env *json, const {bundle} *bundle, lwy_value value, lwy_text_buffer *output) {{\n if(!bundle || !bundle->codec)return LWY_JSON_INVALID;\n return lwy_codec_encode(json,bundle->codec,value,output);\n}}\nlwy_json_status {decode}(lwy_json_env *json, const {bundle} *bundle, lwy_text_view input, lwy_value *output) {{\n if(!bundle || !bundle->codec)return LWY_JSON_INVALID;\n return lwy_codec_decode(json,bundle->codec,input,output);\n}}\n",plan.schema.root.0,ids.len()))?;
        Ok(())
    }
    fn schema_fields(
        &mut self,
        name: &str,
        ty: TypeId,
        ci: usize,
        fields: &[SchemaField],
    ) -> Result<(), RenderRejected> {
        if fields.is_empty() {
            return Ok(());
        }
        self.code(format_args!("static const lwy_schema_field {name}[]={{\n"))?;
        for (fi, f) in fields.iter().enumerate() {
            let text = names::text(&f.wire_name, &mut self.ledger)?;
            let optional = f.presence == FieldPresence::Optional;
            let pty = if optional {
                self.type_expr(self.layouts.optional[&(ty, ci, fi)])
            } else {
                "(lwy_value_type){0,0}".into()
            };
            self.code(format_args!(
                " {{.wire_name={text},.child={},.optional={optional},.presence_type={pty}}},\n",
                f.child.0
            ))?;
        }
        self.c("};\n")
    }
    fn schema_metadata(
        &mut self,
        base: &str,
        sid: SchemaId,
        ty: TypeId,
        node: &SchemaNode,
    ) -> Result<(), RenderRejected> {
        let name = format!("{base}_s{}", sid.0);
        match node {
            SchemaNode::Tuple(elements) if !elements.is_empty() => {
                self.code(format_args!("static const uint32_t {name}_elements[]={{"))?;
                for el in elements {
                    self.code(format_args!("{},", el.0))?;
                }
                self.c("};\n")?;
            }
            SchemaNode::Record { fields, .. } => {
                self.schema_fields(&format!("{name}_fields"), ty, 0, fields)?
            }
            SchemaNode::Union { cases, .. } => {
                for (ci, c) in cases.iter().enumerate() {
                    self.schema_fields(&format!("{name}_c{ci}_fields"), ty, ci, &c.payload)?;
                }
                if !cases.is_empty() {
                    self.code(format_args!(
                        "static const lwy_schema_case {name}_cases[]={{\n"
                    ))?;
                    for (ci, c) in cases.iter().enumerate() {
                        let tag = names::text(&c.tag, &mut self.ledger)?;
                        let fields = if c.payload.is_empty() {
                            "NULL".into()
                        } else {
                            format!("{name}_c{ci}_fields")
                        };
                        let payload = self.type_expr(self.layouts.payload[&(ty, ci)]);
                        self.code(format_args!(" {{.tag={tag},.fields={fields},.field_count={},.payload_type={payload}}},\n",c.payload.len()))?;
                    }
                    self.c("};\n")?;
                }
            }
            SchemaNode::Enum { wire_values, .. } if !wire_values.is_empty() => {
                self.code(format_args!(
                    "static const lwy_text_view {name}_values[]={{\n"
                ))?;
                for value in wire_values {
                    let value = names::text(value, &mut self.ledger)?;
                    self.code(format_args!(" {value},\n"))?;
                }
                self.c("};\n")?;
            }
            _ => {}
        }
        Ok(())
    }
    fn schema_node(
        &mut self,
        base: &str,
        id: SchemaId,
        ty: TypeId,
        node: &SchemaNode,
        plan: &CodecPlan,
    ) -> Result<(), RenderRejected> {
        let name = format!("{base}_s{}", id.0);
        match node {
            SchemaNode::Scalar(kind) => {
                let scalar = match kind {
                    ScalarKind::Bool => "BOOL",
                    ScalarKind::Unit => "UNIT",
                    ScalarKind::String => "STRING",
                    ScalarKind::Bytes => "BYTES",
                    ScalarKind::Json => "JSON",
                    ScalarKind::Int8 => "I8",
                    ScalarKind::Int16 => "I16",
                    ScalarKind::Int32 => "I32",
                    ScalarKind::Int64 => "I64",
                    ScalarKind::UInt8 => "U8",
                    ScalarKind::UInt16 => "U16",
                    ScalarKind::UInt32 => "U32",
                    ScalarKind::UInt64 => "U64",
                    ScalarKind::Float32 => "F32",
                    ScalarKind::Float64 => "F64",
                    ScalarKind::BigInt => "BIGINT",
                    ScalarKind::Decimal => "DECIMAL",
                    ScalarKind::Scalar => "SCALAR",
                    ScalarKind::Duration => "DURATION",
                    _ => return Err(missing()),
                };
                self.code(format_args!(
                    ".kind=LWY_SCHEMA_SCALAR,.scalar=LWY_SCALAR_{scalar}"
                ))?;
            }
            SchemaNode::Never => self.c(".kind=LWY_SCHEMA_NEVER")?,
            SchemaNode::Tuple(elements) => {
                self.c(".kind=LWY_SCHEMA_TUPLE")?;
                if !elements.is_empty() {
                    self.code(format_args!(
                        ",.elements={name}_elements,.element_count={}",
                        elements.len()
                    ))?;
                }
            }
            SchemaNode::Array { element, length } => self.code(format_args!(
                ".kind=LWY_SCHEMA_ARRAY,.first={},.fixed_length={},.length={}",
                element.0,
                length.is_some(),
                length.unwrap_or(0)
            ))?,
            SchemaNode::Map {
                key,
                value,
                representation,
            } => self.code(format_args!(
                ".kind=LWY_SCHEMA_MAP,.first={},.second={},.string_map={}",
                key.0,
                value.0,
                *representation == MapRepresentation::StringObject
            ))?,
            SchemaNode::Set(element) => {
                self.code(format_args!(".kind=LWY_SCHEMA_SET,.first={}", element.0))?
            }
            SchemaNode::Record {
                name: nominal,
                fields,
            } => {
                let nominal = names::text(nominal, &mut self.ledger)?;
                self.code(format_args!(".kind=LWY_SCHEMA_RECORD,.name={nominal}"))?;
                if !fields.is_empty() {
                    self.code(format_args!(
                        ",.fields={name}_fields,.field_count={}",
                        fields.len()
                    ))?;
                }
            }
            SchemaNode::Enum {
                name: nominal,
                wire_values,
            } => {
                let nominal = names::text(nominal, &mut self.ledger)?;
                self.code(format_args!(".kind=LWY_SCHEMA_ENUM,.name={nominal}"))?;
                if !wire_values.is_empty() {
                    self.code(format_args!(
                        ",.wire_values={name}_values,.wire_value_count={}",
                        wire_values.len()
                    ))?;
                }
            }
            SchemaNode::Union {
                name: nominal,
                tag,
                cases,
            } => {
                let nominal = names::text(nominal, &mut self.ledger)?;
                let tag = names::text(tag, &mut self.ledger)?;
                self.code(format_args!(
                    ".kind=LWY_SCHEMA_UNION,.name={nominal},.tag={tag}"
                ))?;
                if !cases.is_empty() {
                    self.code(format_args!(
                        ",.cases={name}_cases,.case_count={}",
                        cases.len()
                    ))?;
                }
            }
            SchemaNode::Option(t) | SchemaNode::Nullable(t) | SchemaNode::Presence(t) => {
                let kind = match node {
                    SchemaNode::Option(_) => "OPTION",
                    SchemaNode::Nullable(_) => "NULLABLE",
                    _ => "PRESENCE",
                };
                self.code(format_args!(".kind=LWY_SCHEMA_{kind},.first={}", t.0))?;
            }
            SchemaNode::Result { ok, error } => self.code(format_args!(
                ".kind=LWY_SCHEMA_RESULT,.first={},.second={}",
                ok.0, error.0
            ))?,
            SchemaNode::Outcome { success, error } => self.code(format_args!(
                ".kind=LWY_SCHEMA_OUTCOME,.first={},.second={}",
                success.0, error.0
            ))?,
            SchemaNode::Newtype { underlying, .. } => {
                let TypeShape::Newtype { identity, .. } =
                    &self.valid.node(ty).ok_or_else(missing)?.shape
                else {
                    return Err(mismatch(ValidationIssue::Conversion));
                };
                let conversion = plan
                    .newtype_conversions
                    .iter()
                    .find(|c| c.ty == ty)
                    .ok_or_else(missing)?;
                let matches: Vec<_> = self
                    .options
                    .factories
                    .iter()
                    .filter(|b| b.identity == *identity && b.conversion == *conversion)
                    .collect();
                let [binding] = matches.as_slice() else {
                    return Err(mismatch(ValidationIssue::Conversion));
                };
                if binding.revision == 0 {
                    return Err(mismatch(ValidationIssue::Conversion));
                }
                let revision = binding.revision;
                let nominal = names::text(&format!("{:?}", identity), &mut self.ledger)?;
                let module = names::text(
                    &format!("{:?}", identity.declaration.module),
                    &mut self.ledger,
                )?;
                let to_wire = names::text(&format!("{:?}", conversion.to_wire), &mut self.ledger)?;
                let from_wire =
                    names::text(&format!("{:?}", conversion.from_wire), &mut self.ledger)?;
                self.code(format_args!(".kind=LWY_SCHEMA_NEWTYPE,.first={},.name={nominal},.owner_module={module},.to_wire_symbol={to_wire},.from_wire_symbol={from_wire},.conversion_revision=UINT64_C({revision})",underlying.0))?;
            }
        }
        Ok(())
    }
}
