//! Exact leaf bindings; algorithms remain with their public helper owners.
use super::emit::Emitter;
use crate::semantic::render::c::context::*;
use crate::semantic::{graph::*, symbol::SymbolRole, validate::*};
pub(in crate::semantic::render::c) fn numeric_kind(kind: ScalarKind) -> Option<&'static str> {
    use ScalarKind::*;
    Some(match kind {
        Int8 => "LWY_NUM_I8",
        Int16 => "LWY_NUM_I16",
        Int32 => "LWY_NUM_I32",
        Int64 => "LWY_NUM_I64",
        UInt8 => "LWY_NUM_U8",
        UInt16 => "LWY_NUM_U16",
        UInt32 => "LWY_NUM_U32",
        UInt64 => "LWY_NUM_U64",
        Float32 => "LWY_NUM_F32",
        Float64 => "LWY_NUM_F64",
        BigInt => "LWY_NUM_BIGINT",
        Decimal => "LWY_NUM_DECIMAL",
        Duration => "LWY_NUMERIC_VALUE_DURATION",
        _ => return None,
    })
}
impl Emitter<'_, '_> {
    pub(in crate::semantic::render::c) fn port_expr(&self, port: &str) -> String {
        if let Some(kind) = port.strip_prefix("range:") {
            format!("lwy_numeric_range_port_v1({kind})")
        } else if port.starts_with("LWY_NUM") {
            format!("lwy_numeric_value_port_v1({port})")
        } else if port == "never" {
            format!(
                "{}_never_port()",
                crate::semantic::render::c::names::token(&self.ns, "scalar")
            )
        } else if port == "scalar" {
            format!(
                "{}_scalar_port()",
                crate::semantic::render::c::names::token(&self.ns, "scalar")
            )
        } else {
            format!("{port}()")
        }
    }
    pub(in crate::semantic::render::c) fn admit_port(
        &mut self,
        port: &str,
    ) -> Result<(), RenderRejected> {
        if port == "never" {
            return Ok(());
        }
        let (api, symbol) = if port.starts_with("range:") {
            (CHelperApi::NumericRange, "lwy_numeric_range_port_v1")
        } else if port.starts_with("LWY_NUM") {
            (CHelperApi::NumericValue, "lwy_numeric_value_port_v1")
        } else {
            match port {
                "lwy_regex_leaf_port" => (CHelperApi::Regex, port),
                "lwy_bytes_leaf_port" => (CHelperApi::Bytes, port),
                "scalar" => (CHelperApi::Text, "lwy_text_string_leaf_port"),
                _ => (CHelperApi::Text, port),
            }
        };
        self.use_helper(api, symbol)?;
        self.decl(format_args!("#include <{}>\n", api.entry()))?;
        Ok(())
    }
    pub(in crate::semantic::render::c) fn scalar_port(&mut self) -> Result<(), RenderRejected> {
        if self.layouts.definitions.iter().any(|l| l.port == "never") {
            let ns = crate::semantic::render::c::names::token(&self.ns, "scalar");
            self.code(format_args!("static lwy_value_status {ns}_never_validate(const void *p,size_t n,uint64_t *work) {{ (void)p;(void)n; if(!work || !*work)return LWY_VALUE_BUDGET; --*work; return LWY_VALUE_TYPE; }}\nstatic lwy_value_leaf_port {ns}_never_port(void) {{return (lwy_value_leaf_port){{1,{ns}_never_validate,NULL}};}}\n"))?;
        }
        if !self
            .valid
            .request()
            .graph
            .nodes
            .iter()
            .any(|n| matches!(n.shape, TypeShape::Scalar(ScalarKind::Scalar)))
        {
            return Ok(());
        }
        self.use_helper(CHelperApi::Text, "lwy_text_validate")?;
        self.use_helper(CHelperApi::Text, "lwy_text_string_leaf_port")?;
        self.h("#include <lwy-app/text.h>\n_Static_assert(LWY_TEXT_ABI_REVISION == 1, \"Text ABI\");\n")?;
        let ns = crate::semantic::render::c::names::token(&self.ns, "scalar");
        self.code(format_args!("static lwy_value_status {ns}_scalar_validate(const void *bytes,size_t size,uint64_t *work) {{\n if(!work)return LWY_VALUE_INVALID;\n lwy_text_env env={{.max_bytes=size,.max_items=size,.work=*work}}; uint64_t count=0;\n lwy_text_status s=lwy_text_validate(&env,(lwy_text_view){{bytes,size}},&count);\n *work=env.work;\n if(s==LWY_TEXT_BUDGET)return LWY_VALUE_BUDGET;\n return s==LWY_TEXT_OK && count==1 ? LWY_VALUE_OK : LWY_VALUE_INVALID;\n}}\nstatic lwy_value_leaf_port {ns}_scalar_port(void) {{\n lwy_value_leaf_port p=lwy_text_string_leaf_port(); p.validate={ns}_scalar_validate; return p;\n}}\n"))?;
        Ok(())
    }
    pub(in crate::semantic::render::c) fn scalar_constructor(
        &mut self,
        id: TypeId,
        kind: ScalarKind,
    ) -> Result<(), RenderRejected> {
        let make = self.symbol(id, SymbolRole::Constructor, None, "make")?;
        let ty = self.type_expr(self.layouts.types[&id]);
        let params = self.context_params();
        if let Some(kind_name) = numeric_kind(kind) {
            self.use_helper(
                CHelperApi::NumericValue,
                if kind == ScalarKind::Duration {
                    "lwy_numeric_duration_box_v1"
                } else {
                    "lwy_numeric_value_box_v1"
                },
            )?;
            self.h("#include <lwy-numeric/value.h>\n_Static_assert(LWY_NUMERIC_VALUE_ABI_REVISION == 1, \"Numeric Value ABI\");\n")?;
            let (input, call): (String, String) = if kind == ScalarKind::Duration {
                (
                    "int64_t input".into(),
                    format!("lwy_numeric_duration_box_v1(context,numbers,{ty},input,output)"),
                )
            } else {
                (
                    "lwy_num_value input".into(),
                    format!(
                        "lwy_numeric_value_box_v1(context,numbers,{ty},{kind_name},input,output)"
                    ),
                )
            };
            self.decl(format_args!("lwy_numeric_value_status {make}({params}, lwy_num_arena *numbers, {input}, lwy_value *output);\n"))?;
            self.code(format_args!("lwy_numeric_value_status {make}({params}, lwy_num_arena *numbers, {input}, lwy_value *output) {{ return {call}; }}\n"))?;
            let view = self.symbol(id, SymbolRole::Accessor, None, "view")?;
            self.use_helper(CHelperApi::NumericValue, "lwy_numeric_value_view_v1")?;
            self.decl(format_args!("lwy_numeric_value_status {view}({params}, lwy_num_arena *numbers, lwy_value value, lwy_num_value *output);\n"))?;
            self.code(format_args!("lwy_numeric_value_status {view}({params}, lwy_num_arena *numbers, lwy_value value, lwy_num_value *output) {{ return lwy_numeric_value_view_v1(context,numbers,value,{ty},{kind_name},output); }}\n"))?;
            return Ok(());
        }
        if kind == ScalarKind::Regex {
            self.use_helper(CHelperApi::Regex, "lwy_regex_value_compile")?;
            self.h("#include <lwy-app/regex.h>\n_Static_assert(LWY_REGEX_PAYLOAD_REVISION == 1, \"Regex payload ABI\");\n")?;
            let args = format!(
                "{params}, lwy_text_env *text, lwy_text_view pattern, lwy_regex_options options, lwy_regex_limits limits"
            );
            self.decl(format_args!("lwy_regex_value_result {make}({args});\n"))?;
            self.code(format_args!("lwy_regex_value_result {make}({args}) {{ return lwy_regex_value_compile(text,context,{ty},pattern,options,limits); }}\n"))?;
            return Ok(());
        }
        let (extra, call, helper): (&str, String, &str) = match kind {
            ScalarKind::Unit => (
                "",
                format!("lwy_value_unit(context,{ty})"),
                "lwy_value_unit",
            ),
            ScalarKind::Bool => (
                ", bool input",
                format!("lwy_value_bool(context,{ty},input)"),
                "lwy_value_bool",
            ),
            ScalarKind::String | ScalarKind::Bytes | ScalarKind::Scalar => (
                ", const void *bytes, size_t size",
                format!("lwy_value_leaf(context,{ty},bytes,size)"),
                "lwy_value_leaf",
            ),
            ScalarKind::Json => (
                ", lwy_value input",
                "lwy_value_retain(context,input)".to_owned(),
                "lwy_value_retain",
            ),
            _ => return Err(missing()),
        };
        self.use_helper(CHelperApi::Value, helper)?;
        self.decl(format_args!("lwy_value_result {make}({params}{extra});\n"))?;
        self.code(format_args!(
            "lwy_value_result {make}({params}{extra}) {{\n"
        ))?;
        if kind == ScalarKind::Json {
            self.c(" if(!json || json->values!=context)return (lwy_value_result){LWY_VALUE_INVALID,{0}};\n")?;
            self.code(format_args!(" lwy_value_status s=lwy_value_check(context,input,{ty});\n if(s!=LWY_VALUE_OK)return (lwy_value_result){{s,{{0}}}};\n"))?;
        }
        self.code(format_args!(" return {call};\n}}\n"))?;
        Ok(())
    }
}
