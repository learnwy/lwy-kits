//! Finite named codec metadata selection. Source profiles remain compile-time closed.
use super::Emitter;
use crate::semantic::{graph::*, symbol::*, validate::*};
use std::collections::BTreeMap;
impl Emitter<'_, '_> {
    pub(super) fn codecs(&mut self) -> Result<(), RenderRejected> {
        let mut groups: BTreeMap<TypeId, Vec<usize>> = BTreeMap::new();
        for (i, plan) in self.valid.codec_plans().iter().enumerate() {
            self.ledger.charge(1)?;
            self.codec(plan, i)?;
            groups.entry(plan.root).or_default().push(i);
        }
        for (root, indices) in groups {
            self.codec_group(root, &indices)?;
        }
        Ok(())
    }
    fn codec_group(&mut self, root: TypeId, indices: &[usize]) -> Result<(), RenderRejected> {
        let base =
            crate::semantic::render::c::names::token(&self.ns, &format!("codec.group:{}", root.0));
        let bundle = format!("{base}_bundle");
        self.api
            .codec_bundles
            .push(crate::semantic::render::c::CCodecBundleApi {
                root: root.0,
                bundle_type: bundle.clone(),
                close: format!("{base}_close"),
            });
        self.decl(format_args!(
            "typedef struct {{ uint32_t selected; union {{\n"
        ))?;
        for i in indices {
            let plan = crate::semantic::render::c::names::token(
                &self.ns,
                &format!("codec.plan:{}:{i}", root.0),
            );
            self.decl(format_args!(" {plan}_bundle p{i};\n"))?;
        }
        self.decl(format_args!(" }} data; }} {bundle};\n"))?;
        let schema = self.symbol(root, SymbolRole::CodecSchema, None, "codec_schema")?;
        let identity = self.symbol(root, SymbolRole::CodecIdentity, None, "codec_identity")?;
        let encode = self.symbol(root, SymbolRole::CodecEncode, None, "codec_encode")?;
        let decode = self.symbol(root, SymbolRole::CodecDecode, None, "codec_decode")?;
        self.decl(format_args!("lwy_json_status {schema}(lwy_json_env *, {bundle} *, uint32_t selection, const lwy_codec_factory *, size_t);\nconst lwy_codec_identity *{identity}(uint32_t selection);\nvoid {base}_close(lwy_json_env *, {bundle} *);\nlwy_json_status {encode}(lwy_json_env *, const {bundle} *, lwy_value, lwy_text_buffer *);\nlwy_json_status {decode}(lwy_json_env *, const {bundle} *, lwy_text_view, lwy_value *);\n"))?;
        self.code(format_args!("lwy_json_status {schema}(lwy_json_env *json, {bundle} *bundle, uint32_t selection, const lwy_codec_factory *factories, size_t count) {{\n if(!bundle || bundle->selected)return LWY_JSON_INVALID;\n lwy_json_status s;\n switch(selection){{\n"))?;
        for i in indices {
            let plan = crate::semantic::render::c::names::token(
                &self.ns,
                &format!("codec.plan:{}:{i}", root.0),
            );
            self.code(format_args!(" case {i}: s={plan}_schema(json,&bundle->data.p{i},factories,count); if(s==LWY_JSON_OK)bundle->selected={}; return s;\n",i+1))?;
        }
        self.c(" default:return LWY_JSON_PROFILE;\n }\n}\n")?;
        self.code(format_args!(
            "const lwy_codec_identity *{identity}(uint32_t selection) {{ switch(selection){{\n"
        ))?;
        for i in indices {
            let plan = crate::semantic::render::c::names::token(
                &self.ns,
                &format!("codec.plan:{}:{i}", root.0),
            );
            self.code(format_args!(" case {i}:return &{plan}_identity;\n"))?;
        }
        self.c(" default:return NULL;\n }}\n")?;
        self.code(format_args!("void {base}_close(lwy_json_env *json, {bundle} *bundle) {{ if(!bundle)return; switch(bundle->selected){{\n"))?;
        for i in indices {
            let plan = crate::semantic::render::c::names::token(
                &self.ns,
                &format!("codec.plan:{}:{i}", root.0),
            );
            self.code(format_args!(
                " case {}:{plan}_close(json,&bundle->data.p{i});break;\n",
                i + 1
            ))?;
        }
        self.c(" default:break; } bundle->selected=0;\n}\n")?;
        for (name, output, args, call) in [
            (&encode, "lwy_text_buffer", "lwy_value value", "value"),
            (&decode, "lwy_value", "lwy_text_view input", "input"),
        ] {
            let operation = if name == &encode { "encode" } else { "decode" };
            self.code(format_args!("lwy_json_status {name}(lwy_json_env *json, const {bundle} *bundle, {args}, {output} *output) {{\n if(!bundle)return LWY_JSON_INVALID;\n switch(bundle->selected){{\n"))?;
            for i in indices {
                let plan = crate::semantic::render::c::names::token(
                    &self.ns,
                    &format!("codec.plan:{}:{i}", root.0),
                );
                self.code(format_args!(
                    " case {}:return {plan}_{operation}(json,&bundle->data.p{i},{call},output);\n",
                    i + 1
                ))?;
            }
            self.c(" default:return LWY_JSON_INVALID;\n }}\n")?;
        }
        // Codec<T,P> values select only metadata for their exact compile-time P.
        for node in &self.valid.request().graph.nodes {
            let TypeShape::Codec { value, profile } = &node.shape else {
                continue;
            };
            if *value != root {
                continue;
            }
            let selected: Vec<_> = indices
                .iter()
                .filter(|i| self.valid.codec_plans()[**i].identity.profile == *profile)
                .copied()
                .collect();
            if selected.is_empty() {
                return Err(crate::semantic::render::c::context::missing());
            }
            self.codec_type(
                node.id, &bundle, &base, &schema, &identity, &encode, &decode, &selected,
            )?;
        }
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn codec_type(
        &mut self,
        id: TypeId,
        bundle: &str,
        base: &str,
        schema: &str,
        identity: &str,
        encode: &str,
        decode: &str,
        selected: &[usize],
    ) -> Result<(), RenderRejected> {
        let init = self.symbol(id, SymbolRole::CodecSchema, None, "codec_schema")?;
        let version = self.symbol(id, SymbolRole::CodecIdentity, None, "codec_identity")?;
        let enc = self.symbol(id, SymbolRole::CodecEncode, None, "codec_encode")?;
        let dec = self.symbol(id, SymbolRole::CodecDecode, None, "codec_decode")?;
        self.use_helper(
            crate::semantic::render::c::CHelperApi::Value,
            "lwy_value_inspect",
        )?;
        let ty = self.type_expr(self.layouts.types[&id]);
        self.decl(format_args!("lwy_json_status {init}(lwy_json_env *, {bundle} *, lwy_value codec, const lwy_codec_factory *, size_t);\nconst lwy_codec_identity *{version}(lwy_json_env *, lwy_value codec);\nlwy_json_status {enc}(lwy_json_env *, const {bundle} *, lwy_value, lwy_text_buffer *);\nlwy_json_status {dec}(lwy_json_env *, const {bundle} *, lwy_text_view, lwy_value *);\n"))?;
        self.code(format_args!("lwy_json_status {init}(lwy_json_env *json, {bundle} *bundle, lwy_value codec, const lwy_codec_factory *factories, size_t count) {{ if(!json)return LWY_JSON_INVALID; uint64_t tag=0;size_t children=0; if(lwy_value_inspect(json->values,codec,{ty},&tag,&children)!=LWY_VALUE_OK)return LWY_JSON_FOREIGN; switch(tag){{\n"))?;
        for (tag, i) in selected.iter().enumerate() {
            self.code(format_args!(
                "case {tag}:return {schema}(json,bundle,{i},factories,count);\n"
            ))?;
        }
        self.c("default:return LWY_JSON_PROFILE;}}\n")?;
        self.code(format_args!("const lwy_codec_identity *{version}(lwy_json_env *json, lwy_value codec) {{if(!json)return NULL;uint64_t tag=0;size_t children=0;if(lwy_value_inspect(json->values,codec,{ty},&tag,&children)!=LWY_VALUE_OK)return NULL;switch(tag){{\n"))?;
        for (tag, i) in selected.iter().enumerate() {
            self.code(format_args!("case {tag}:return {identity}({i});\n"))?;
        }
        self.c("default:return NULL;}}\n")?;
        let active = selected
            .iter()
            .map(|i| format!("bundle->selected=={}", i + 1))
            .collect::<Vec<_>>()
            .join(" || ");
        self.code(format_args!("lwy_json_status {enc}(lwy_json_env *json, const {bundle} *bundle, lwy_value value, lwy_text_buffer *output) {{if(!bundle || !({active}))return LWY_JSON_PROFILE;return {encode}(json,bundle,value,output);}}\nlwy_json_status {dec}(lwy_json_env *json, const {bundle} *bundle, lwy_text_view input, lwy_value *output) {{if(!bundle || !({active}))return LWY_JSON_PROFILE;return {decode}(json,bundle,input,output);}}\n"))?;
        let _ = base;
        Ok(())
    }
}
