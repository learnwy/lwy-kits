//! Range representation bindings; arithmetic and frame validation stay with NumericValue.
use crate::semantic::render::c::{context::*, emission::emit::Emitter};
use crate::semantic::{graph::*, symbol::SymbolRole, validate::*};
pub(in crate::semantic::render::c) fn range_marker(kind: ScalarKind) -> Option<&'static str> {
    Some(match kind {
        ScalarKind::Int8 => "range:LWY_NUM_I8",
        ScalarKind::Int16 => "range:LWY_NUM_I16",
        ScalarKind::Int32 => "range:LWY_NUM_I32",
        ScalarKind::Int64 => "range:LWY_NUM_I64",
        ScalarKind::UInt8 => "range:LWY_NUM_U8",
        ScalarKind::UInt16 => "range:LWY_NUM_U16",
        ScalarKind::UInt32 => "range:LWY_NUM_U32",
        ScalarKind::UInt64 => "range:LWY_NUM_U64",
        _ => return None,
    })
}
impl Emitter<'_, '_> {
    pub(in crate::semantic::render::c) fn range_constructor(
        &mut self,
        id: TypeId,
        element: TypeId,
    ) -> Result<(), RenderRejected> {
        let TypeShape::Scalar(kind) = self.valid.node(element).ok_or_else(missing)?.shape else {
            return Err(missing());
        };
        let kind = range_marker(kind)
            .and_then(|s| s.strip_prefix("range:"))
            .ok_or_else(missing)?;
        self.use_helper(CHelperApi::NumericRange, "lwy_numeric_range_pack_v1")?;
        self.use_helper(CHelperApi::NumericRange, "lwy_numeric_range_view_v1")?;
        self.h("#include <lwy-numeric/range.h>\n_Static_assert(LWY_NUMERIC_RANGE_ABI_REVISION == 1, \"Numeric Range ABI\");\n")?;
        let ty = self.type_expr(self.layouts.types[&id]);
        let params = self.context_params();
        let make = self.symbol(id, SymbolRole::Constructor, None, "make")?;
        let view = self.symbol(id, SymbolRole::Accessor, None, "view")?;
        self.decl(format_args!("lwy_numeric_value_status {make}({params}, lwy_num_arena *numbers, lwy_num_range input, lwy_value *output);\nlwy_numeric_value_status {view}({params}, lwy_num_arena *numbers, lwy_value value, lwy_num_range *output);\n"))?;
        self.code(format_args!("lwy_numeric_value_status {make}({params}, lwy_num_arena *numbers, lwy_num_range input, lwy_value *output) {{return lwy_numeric_range_pack_v1(context,numbers,{ty},{kind},input,output);}}\nlwy_numeric_value_status {view}({params}, lwy_num_arena *numbers, lwy_value value, lwy_num_range *output) {{return lwy_numeric_range_view_v1(context,numbers,value,{ty},{kind},output);}}\n"))?;
        Ok(())
    }
}
