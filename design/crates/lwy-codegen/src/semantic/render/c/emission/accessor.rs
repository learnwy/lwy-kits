//! Actual scalar views, callable invocation and structural projection APIs.
use super::emit::Emitter;
use crate::semantic::render::c::context::*;
use crate::semantic::{graph::*, symbol::*, validate::*};
impl Emitter<'_, '_> {
    pub(in crate::semantic::render::c) fn structural_accessor(
        &mut self,
        node: &TypeNode,
    ) -> Result<(), RenderRejected> {
        match node.shape {
            TypeShape::Range(_)
            | TypeShape::Record { .. }
            | TypeShape::Union { .. }
            | TypeShape::Newtype { .. }
            | TypeShape::Scalar(ScalarKind::Never) => return Ok(()),
            TypeShape::Scalar(kind) if super::scalar::numeric_kind(kind).is_some() => return Ok(()),
            _ => {}
        }
        let name = self.symbol(node.id, SymbolRole::Accessor, None, "read")?;
        let params = self.value_params();
        let ty = self.type_expr(self.layouts.types[&node.id]);
        match node.shape {
            TypeShape::Scalar(ScalarKind::String | ScalarKind::Scalar | ScalarKind::Bytes) => {
                self.use_helper(CHelperApi::Value, "lwy_value_leaf_view")?;
                self.decl(format_args!(
                    "lwy_value_status {name}({params}, const void **bytes, size_t *size);\n"
                ))?;
                self.code(format_args!("lwy_value_status {name}({params}, const void **bytes, size_t *size) {{ return lwy_value_leaf_view(context,value,{ty},bytes,size); }}\n"))?;
            }
            TypeShape::Scalar(ScalarKind::Regex) => {
                self.use_helper(CHelperApi::Regex, "lwy_regex_value_open")?;
                self.decl(format_args!("lwy_regex_value_status {name}({params}, lwy_text_env *text, lwy_regex_limits limits, lwy_regex **output);\n"))?;
                self.code(format_args!("lwy_regex_value_status {name}({params}, lwy_text_env *text, lwy_regex_limits limits, lwy_regex **output) {{ return lwy_regex_value_open(text,context,value,{ty},limits,output); }}\n"))?;
            }
            TypeShape::Callable(_) => {
                self.use_helper(CHelperApi::Value, "lwy_value_call")?;
                self.decl(format_args!(
                    "lwy_value_result {name}({params}, const lwy_value *arguments, size_t count);\n"
                ))?;
                self.code(format_args!("lwy_value_result {name}({params}, const lwy_value *arguments, size_t count) {{return lwy_value_call(context,value,{ty},arguments,count);}}\n"))?;
            }
            _ => {
                self.use_helper(CHelperApi::Value, "lwy_value_inspect")?;
                self.use_helper(CHelperApi::Value, "lwy_value_child")?;
                self.decl(format_args!("/* child=NULL requests metadata only; a non-null child must be empty. */\nlwy_value_status {name}({params}, size_t index, lwy_value *child, uint64_t *tag, size_t *count);\n"))?;
                let guard = if matches!(node.shape, TypeShape::Scalar(ScalarKind::Json)) {
                    " if(!json || json->values!=context)return LWY_VALUE_INVALID;\n"
                } else {
                    ""
                };
                self.code(format_args!("lwy_value_status {name}({params}, size_t index, lwy_value *child, uint64_t *tag, size_t *count) {{\n{guard} if(child && child->owner)return LWY_VALUE_INVALID;\n uint64_t actual_tag=0;size_t actual_count=0;\n lwy_value_status s=lwy_value_inspect(context,value,{ty},&actual_tag,&actual_count);\n if(s!=LWY_VALUE_OK)return s;\n if(child){{lwy_value_result r=lwy_value_child(context,value,{ty},index);if(r.status!=LWY_VALUE_OK)return r.status;*child=r.value;}}\n if(tag)*tag=actual_tag;if(count)*count=actual_count;return LWY_VALUE_OK;\n}}\n"))?;
            }
        }
        Ok(())
    }
}
