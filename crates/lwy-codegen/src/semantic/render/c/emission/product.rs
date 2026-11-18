//! Product constructor ownership and exactly-once optional presence.
use super::Emitter;
use crate::semantic::render::c::CHelperApi;
use crate::semantic::{graph::*, symbol::*, validate::*};
impl Emitter<'_, '_> {
    pub(super) fn product(
        &mut self,
        id: TypeId,
        ci: usize,
        member: Option<&str>,
        fields: &[RenderedField],
        union: Option<usize>,
    ) -> Result<(), RenderRejected> {
        if fields.iter().any(|f| f.visibility == Visibility::Private) {
            return Ok(());
        }
        let suffix = union.map_or("make".into(), |i| format!("case_{i}"));
        let name = self.symbol(id, SymbolRole::Constructor, member, &suffix)?;
        let params = self.context_params();
        self.decl(format_args!("lwy_value_result {name}({params}"))?;
        self.code(format_args!("lwy_value_result {name}({params}"))?;
        for (fi, f) in fields.iter().enumerate() {
            if f.optional {
                self.decl(format_args!(", bool present_{fi}"))?;
                self.code(format_args!(", bool present_{fi}"))?;
            }
            self.decl(format_args!(", lwy_value f{fi}"))?;
            self.code(format_args!(", lwy_value f{fi}"))?;
        }
        self.h(");\n")?;
        self.c(") {\n")?;
        self.use_helper(CHelperApi::Value, "lwy_value_construct")?;
        self.use_helper(CHelperApi::Value, "lwy_value_release")?;
        self.code(format_args!(
            " lwy_value items[{}]={{0}};\n lwy_value_result r={{LWY_VALUE_OK,{{0}}}}; (void)items;\n",
            fields.len().max(1)
        ))?;
        for (fi, f) in fields.iter().enumerate() {
            if f.optional {
                let pty = self.type_expr(self.layouts.optional[&(id, ci, fi)]);
                self.code(format_args!(" r=lwy_value_construct(context,{pty},present_{fi}?1:0,present_{fi}?&f{fi}:NULL,present_{fi}?1:0);\n if(r.status!=LWY_VALUE_OK)goto cleanup;\n items[{fi}]=r.value;\n"))?;
            } else {
                self.code(format_args!(" items[{fi}]=f{fi};\n"))?;
            }
        }
        let parent = self.type_expr(self.layouts.types[&id]);
        if let Some(tag) = union {
            let pi = self.layouts.payload[&(id, ci)];
            if pi == usize::MAX {
                self.code(format_args!(
                    " r=lwy_value_construct(context,{parent},{tag},NULL,0);\n"
                ))?;
            } else {
                let pty = self.type_expr(pi);
                self.code(format_args!(" r=lwy_value_construct(context,{pty},0,items,{});\n if(r.status==LWY_VALUE_OK){{ lwy_value payload=r.value; r=lwy_value_construct(context,{parent},{tag},&payload,1); lwy_value_release(context,&payload); }}\n",fields.len()))?;
            }
        } else {
            self.code(format_args!(
                " r=lwy_value_construct(context,{parent},0,items,{});\n",
                fields.len()
            ))?;
        }
        if fields.iter().any(|f| f.optional) {
            self.c("cleanup:\n")?;
        }
        for (fi, f) in fields.iter().enumerate() {
            if f.optional {
                self.code(format_args!(
                    " if(items[{fi}].owner)lwy_value_release(context,&items[{fi}]);\n"
                ))?;
            }
        }
        self.c(" return r;\n}\n")?;
        Ok(())
    }
}
