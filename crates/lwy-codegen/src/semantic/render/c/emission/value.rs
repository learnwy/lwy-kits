//! Ordinary constructors/accessors through the immutable public Value API.
use super::Emitter;
use crate::semantic::{
    graph::*,
    render::c::{context::*, names},
    symbol::*,
    validate::*,
};
use std::collections::BTreeSet;
impl Emitter<'_, '_> {
    pub(in crate::semantic::render::c) fn type_expr(&self, index: usize) -> String {
        if index == usize::MAX {
            return "(lwy_value_type){0,0}".into();
        }
        if self.layouts.json.contains(&index) {
            return "json->types[0]".into();
        }
        let hash = names::digest(format!("{}:{index}", self.ns).as_bytes()).0;
        format!(
            "(lwy_value_type){{UINT64_C(0x{}),UINT64_C(0x{})}}",
            &hash[..16],
            &hash[16..32]
        )
    }
    pub(in crate::semantic::render::c) fn context_params(&self) -> &'static str {
        if self.layouts.json.is_empty() {
            "lwy_value_context *context"
        } else {
            "lwy_value_context *context, lwy_json_env *json"
        }
    }
    pub(in crate::semantic::render::c) fn value_params(&self) -> String {
        format!("{}, lwy_value value", self.context_params())
    }
    pub(super) fn values(&mut self) -> Result<(), RenderRejected> {
        let ns = names::token(&self.ns, "presence");
        if !self.layouts.json.is_empty() {
            self.h("#include <lwy-app/codec.h>\n_Static_assert(LWY_CODEC_ABI_REVISION == 1, \"Codec ABI\");\n")?;
        }
        if !self.layouts.affine.is_empty() {
            self.h("#include <lwy-app/runtime-resource.h>\n_Static_assert(LWY_RUNTIME_ABI_REVISION == 2, \"Runtime ABI\");\n")?;
        }
        self.decl(format_args!("typedef struct {{ lwy_value_status status; bool present; lwy_value value; }} {}_presence;\n",ns))?;
        self.declarations()?;
        for (ty, index) in &self.layouts.types {
            if self.layouts.json.contains(index) {
                continue;
            }
            let hash = names::digest(format!("{}:{index}", self.ns).as_bytes()).0;
            let id = u64::from_str_radix(&hash[..16], 16)
                .map_err(|_| mismatch(ValidationIssue::Identity))?;
            let revision = u64::from_str_radix(&hash[16..32], 16)
                .map_err(|_| mismatch(ValidationIssue::Identity))?;
            if id == 0 || revision == 0 {
                return Err(mismatch(ValidationIssue::Identity));
            }
            self.api
                .value_types
                .push(crate::semantic::render::c::CValueTypeApi {
                    ty: ty.0,
                    id,
                    revision,
                });
        }
        self.scalar_port()?;
        self.register()?;
        for n in &self.valid.request().graph.nodes {
            if !self.layouts.types.contains_key(&n.id) {
                continue;
            }
            let index = self.layouts.types[&n.id];
            let ty = self.type_expr(index);
            let params = self.value_params();
            let clone = self.symbol(n.id, SymbolRole::Clone, None, "clone")?;
            self.use_helper(CHelperApi::Value, "lwy_value_check")?;
            self.use_helper(CHelperApi::Value, "lwy_value_retain")?;
            self.decl(format_args!("lwy_value_result {clone}({params});\n"))?;
            let guard = if self.layouts.json.contains(&index) {
                " if(!json || json->values!=context)return (lwy_value_result){LWY_VALUE_INVALID,{0}};\n"
            } else {
                ""
            };
            self.code(format_args!("lwy_value_result {clone}({params}) {{\n{guard} lwy_value_status s=lwy_value_check(context,value,{ty});\n if(s!=LWY_VALUE_OK) return (lwy_value_result){{s,{{0}}}};\n return lwy_value_retain(context,value);\n}}\n"))?;
            let release = self.symbol(n.id, SymbolRole::Release, None, "release")?;
            self.use_helper(CHelperApi::Value, "lwy_value_release")?;
            let context = self.context_params();
            self.decl(format_args!(
                "lwy_value_status {release}({context}, lwy_value *value);\n"
            ))?;
            let guard = if self.layouts.json.contains(&index) {
                " if(!json || json->values!=context)return LWY_VALUE_INVALID;\n"
            } else {
                ""
            };
            self.code(format_args!("lwy_value_status {release}({context}, lwy_value *value) {{\n{guard} if(!value) return LWY_VALUE_INVALID;\n lwy_value_status s=lwy_value_check(context,*value,{ty});\n if(s!=LWY_VALUE_OK) return s;\n return lwy_value_release(context,value);\n}}\n"))?;
            self.constructors(n)?;
            self.structural_accessor(n)?;
        }
        for a in &self.valid.request().graph.aliases {
            if a.visibility != Visibility::Public {
                continue;
            }
            let hash = names::digest(format!("{:?}", a.symbol).as_bytes()).0;
            let name = format!("{}_a{}", ns, &hash[..16]);
            self.decl(format_args!(
                "typedef {} {name};\n",
                self.type_name(a.target)
            ))?;
            self.rendered.alias_symbols.push(AliasSymbol {
                symbol: a.symbol.clone(),
                target: a.target,
                emitted: EmittedSymbol {
                    module: vec![self.ns.clone()],
                    name,
                    artifact: self.header.clone(),
                },
            });
        }
        Ok(())
    }
    fn register(&mut self) -> Result<(), RenderRejected> {
        let ns = self.ns.clone();
        let count = self.layouts.definitions.len();
        if count == 0 {
            return Ok(());
        }
        let registration = names::token(&ns, "register");
        self.api.registration = Some(registration.clone());
        let params = self.context_params();
        self.decl(format_args!("lwy_value_status {registration}({params});\n"))?;
        self.code(format_args!(
            "lwy_value_status {registration}({params}) {{\n"
        ))?;
        if !self.layouts.json.is_empty() {
            self.c(" if(!json || json->values!=context)return LWY_VALUE_INVALID;\n")?;
        }
        let mut identities = BTreeSet::new();
        for i in 0..count {
            let expr = self.type_expr(i);
            if !self.layouts.json.contains(&i) && !identities.insert(expr.clone()) {
                return Err(failure(
                    RenderRejectCode::NameCollision,
                    ValidationIssue::Identity,
                ));
            }
            self.code(format_args!(
                " const lwy_value_type t{i}={expr}; (void)t{i};\n"
            ))?;
        }
        for i in 0..count {
            let layout = self.layouts.definitions[i].clone();
            if layout.length > usize::MAX as u64
                || (self.options.abi.pointer_bits == 32 && layout.length > u32::MAX as u64)
            {
                return Err(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
            }
            if !layout.members.is_empty() {
                self.code(format_args!(" const lwy_value_type m{i}[]={{"))?;
                for dep in &layout.members {
                    if *dep == usize::MAX {
                        self.c("{0,0},")?;
                    } else {
                        self.code(format_args!("t{dep},"))?;
                    }
                }
                self.c("};\n")?;
            }
            if !layout.port.is_empty() {
                self.admit_port(layout.port)?;
            }
        }
        let ordinary = count - self.layouts.json.len();
        if ordinary > 0 {
            self.c(" const lwy_value_schema schemas[]={\n")?;
            for i in 0..count {
                if self.layouts.json.contains(&i) {
                    continue;
                }
                let layout = self.layouts.definitions[i].clone();
                let members = if layout.members.is_empty() {
                    "NULL".into()
                } else {
                    format!("m{i}")
                };
                self.code(format_args!(
                    " {{.type=t{i},.kind={},.members={members},.member_count={},.array_length={}",
                    layout.kind,
                    layout.members.len(),
                    layout.length
                ))?;
                if !layout.port.is_empty() {
                    let port = self.port_expr(layout.port);
                    self.code(format_args!(",.leaf={port}"))?;
                }
                self.c("},\n")?;
            }
            self.c(" };\n")?;
            self.use_helper(CHelperApi::Value, "lwy_value_types_add")?;
            self.code(format_args!(
                " return lwy_value_types_add(context,schemas,{ordinary});\n}}\n"
            ))?;
        } else {
            self.c(" (void)context; return LWY_VALUE_OK;\n}\n")?;
        }
        Ok(())
    }
    fn constructors(&mut self, n: &TypeNode) -> Result<(), RenderRejected> {
        let ty = self.type_expr(self.layouts.types[&n.id]);
        let params = self.context_params();
        if self.layouts.definitions[self.layouts.types[&n.id]].port == "never" {
            return Ok(());
        }
        match &n.shape {
            TypeShape::Newtype { .. } | TypeShape::Scalar(ScalarKind::Never) => {}
            TypeShape::Scalar(k) => self.scalar_constructor(n.id, *k)?,
            TypeShape::Range(element) => self.range_constructor(n.id, *element)?,
            TypeShape::Record { fields, .. } => {
                self.product(n.id, 0, None, fields, None)?;
                self.accessors(n.id, 0, fields, None)?;
            }
            TypeShape::Enum { cases, .. } => {
                for (ci, case) in cases.iter().enumerate() {
                    if case.constructor_visibility == Visibility::Public {
                        let name = self.symbol(
                            n.id,
                            SymbolRole::Constructor,
                            Some(&case.name),
                            &format!("case_{ci}"),
                        )?;
                        self.use_helper(CHelperApi::Value, "lwy_value_construct")?;
                        self.decl(format_args!("lwy_value_result {name}({params});\n"))?;
                        self.code(format_args!("lwy_value_result {name}({params}) {{ return lwy_value_construct(context,{ty},{ci},NULL,0); }}\n"))?;
                    }
                }
            }
            TypeShape::Union { cases, .. } => {
                for (ci, case) in cases.iter().enumerate() {
                    if case.constructor_visibility == Visibility::Public {
                        self.product(n.id, ci, Some(&case.name), &case.fields, Some(ci))?;
                    }
                    self.case_accessor(n.id, ci, case)?;
                }
            }
            TypeShape::Callable(_) => {
                let make = self.symbol(n.id, SymbolRole::Constructor, None, "make")?;
                self.use_helper(CHelperApi::Value, "lwy_value_group_member")?;
                self.use_helper(CHelperApi::Value, "lwy_value_release")?;
                self.decl(format_args!(
                    "lwy_value_result {make}({params}, lwy_value_group group, size_t entry);\n"
                ))?;
                self.code(format_args!("lwy_value_result {make}({params}, lwy_value_group group, size_t entry) {{\n lwy_value_result r=lwy_value_group_member(context,group,entry);\n if(r.status!=LWY_VALUE_OK)return r;\n lwy_value_status s=lwy_value_check(context,r.value,{ty});\n if(s!=LWY_VALUE_OK){{lwy_value_release(context,&r.value);return (lwy_value_result){{s,{{0}}}};}}\n return r;\n}}\n"))?;
            }
            _ => {
                let make = self.symbol(n.id, SymbolRole::Constructor, None, "make")?;
                let (helper, api) = match n.shape {
                    TypeShape::Map { .. } => ("lwy_value_map", CHelperApi::Collections),
                    TypeShape::Set(_) => ("lwy_value_set", CHelperApi::Collections),
                    _ => ("lwy_value_construct", CHelperApi::Value),
                };
                self.use_helper(api, helper)?;
                if api == CHelperApi::Collections {
                    self.h("#include <lwy-app/collections.h>\n")?;
                }
                self.decl(format_args!("lwy_value_result {make}({params}, uint64_t tag, const lwy_value *items, size_t count);\n"))?;
                self.code(format_args!("lwy_value_result {make}({params}, uint64_t tag, const lwy_value *items, size_t count) {{\n"))?;
                if api == CHelperApi::Collections {
                    self.code(format_args!(" if(tag!=0)return (lwy_value_result){{LWY_VALUE_INVALID,{{0}}}};\n return {helper}(context,{ty},items,count);\n}}\n"))?;
                } else {
                    self.code(format_args!(
                        " return {helper}(context,{ty},tag,items,count);\n}}\n"
                    ))?;
                }
            }
        }
        Ok(())
    }
    fn accessors(
        &mut self,
        id: TypeId,
        ci: usize,
        fields: &[RenderedField],
        union: Option<usize>,
    ) -> Result<(), RenderRejected> {
        let ns = names::token(&self.ns, "presence");
        let params = self.value_params();
        let ty = self.type_expr(self.layouts.types[&id]);
        for (fi, f) in fields.iter().enumerate() {
            if f.visibility != Visibility::Public {
                continue;
            }
            // The shared key has no case component: ambiguous union fields need
            // a contract correction instead of publishing duplicate bindings.
            if self.rendered.symbols.iter().any(|s| {
                s.key
                    == SymbolKey {
                        ty: id,
                        role: SymbolRole::Accessor,
                        member: Some(f.name.clone()),
                    }
            }) {
                return Err(mismatch(ValidationIssue::Symbol));
            }
            let name = self.symbol(
                id,
                SymbolRole::Accessor,
                Some(&f.name),
                &format!("field_{ci}_{fi}"),
            )?;
            self.use_helper(CHelperApi::Value, "lwy_value_child")?;
            self.use_helper(CHelperApi::Value, "lwy_value_inspect")?;
            self.decl(format_args!("{}_presence {name}({params});\n", ns))?;
            self.code(format_args!(
                "{}_presence {name}({params}) {{\n lwy_value_result r;\n",
                ns
            ))?;
            if let Some(tag) = union {
                let pty = self.type_expr(self.layouts.payload[&(id, ci)]);
                self.code(format_args!(" uint64_t tag=0; size_t count;\n lwy_value_status s=lwy_value_inspect(context,value,{ty},&tag,&count);\n if(s!=LWY_VALUE_OK)return ({}_presence){{s,false,{{0}}}};\n if(tag!={tag})return ({}_presence){{LWY_VALUE_TYPE,false,{{0}}}};\n r=lwy_value_child(context,value,{ty},0);\n if(r.status!=LWY_VALUE_OK)return ({}_presence){{r.status,false,{{0}}}};\n lwy_value payload=r.value; r=lwy_value_child(context,payload,{pty},{fi});\n lwy_value_release(context,&payload);\n",ns,ns,ns))?;
            } else {
                self.code(format_args!(
                    " r=lwy_value_child(context,value,{ty},{fi});\n"
                ))?;
            }
            if f.optional {
                let pty = self.type_expr(self.layouts.optional[&(id, ci, fi)]);
                self.code(format_args!(" if(r.status!=LWY_VALUE_OK)return ({}_presence){{r.status,false,{{0}}}};\n lwy_value presence=r.value; uint64_t tag=0; size_t count;\n lwy_value_status s=lwy_value_inspect(context,presence,{pty},&tag,&count);\n if(s==LWY_VALUE_OK && tag==1)r=lwy_value_child(context,presence,{pty},0);else r=(lwy_value_result){{s,{{0}}}};\n lwy_value_release(context,&presence);\n return ({}_presence){{r.status,tag==1,r.value}};\n",ns,ns))?;
            } else {
                self.code(format_args!(
                    " return ({}_presence){{r.status,r.status==LWY_VALUE_OK,r.value}};\n",
                    ns
                ))?;
            }
            self.c("}\n")?;
        }
        Ok(())
    }
}
