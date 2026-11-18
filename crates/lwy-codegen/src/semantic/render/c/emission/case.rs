//! Case-named union accessors preserve payload order without widening SymbolKey.
use super::emit::Emitter;
use crate::semantic::render::c::context::*;
use crate::semantic::{graph::*, symbol::*, validate::*};
impl Emitter<'_, '_> {
    pub(in crate::semantic::render::c) fn case_accessor(
        &mut self,
        id: TypeId,
        ci: usize,
        case: &UnionCase,
    ) -> Result<(), RenderRejected> {
        let name = self.symbol(
            id,
            SymbolRole::Accessor,
            Some(&case.name),
            &format!("read_case_{ci}"),
        )?;
        let output = format!("{name}_payload");
        self.decl(format_args!("typedef struct {{\n"))?;
        let public: Vec<_> = case
            .fields
            .iter()
            .enumerate()
            .filter(|(_, f)| f.visibility == Visibility::Public)
            .collect();
        if public.is_empty() {
            self.h(" uint8_t unit;\n")?;
        }
        let ns = crate::semantic::render::c::names::token(&self.ns, "presence");
        for (fi, _) in &public {
            self.decl(format_args!(" {ns}_presence field_{fi};\n"))?;
        }
        self.decl(format_args!("}} {output};\n"))?;
        let params = self.value_params();
        self.decl(format_args!(
            "lwy_value_status {name}({params}, {output} *output);\n"
        ))?;
        self.code(format_args!("lwy_value_status {name}({params}, {output} *output) {{\n if(!output)return LWY_VALUE_INVALID;\n"))?;
        for (fi, _) in &public {
            self.code(format_args!(
                " if(output->field_{fi}.value.owner)return LWY_VALUE_INVALID;\n"
            ))?;
        }
        self.use_helper(CHelperApi::Value, "lwy_value_inspect")?;
        let ty = self.type_expr(self.layouts.types[&id]);
        self.code(format_args!(" uint64_t tag=0; size_t count=0; lwy_value_status s=lwy_value_inspect(context,value,{ty},&tag,&count);\n if(s!=LWY_VALUE_OK)return s;\n if(tag!={ci})return LWY_VALUE_TYPE;\n {output} result={{0}};\n"))?;
        if !public.is_empty() {
            self.use_helper(CHelperApi::Value, "lwy_value_child")?;
            self.use_helper(CHelperApi::Value, "lwy_value_release")?;
            let pty = self.type_expr(self.layouts.payload[&(id, ci)]);
            self.code(format_args!(" lwy_value_result child=lwy_value_child(context,value,{ty},0);\n if(child.status!=LWY_VALUE_OK)return child.status;\n lwy_value payload=child.value;\n"))?;
            for (fi, f) in &public {
                self.code(format_args!(" child=lwy_value_child(context,payload,{pty},{fi});\n if(child.status!=LWY_VALUE_OK){{s=child.status;goto cleanup;}}\n"))?;
                if f.optional {
                    let presence = self.type_expr(self.layouts.optional[&(id, ci, *fi)]);
                    self.code(format_args!(" lwy_value presence_{fi}=child.value;\n s=lwy_value_inspect(context,presence_{fi},{presence},&tag,&count);\n if(s==LWY_VALUE_OK && tag==1)child=lwy_value_child(context,presence_{fi},{presence},0);else child=(lwy_value_result){{s,{{0}}}};\n lwy_value_release(context,&presence_{fi});\n if(child.status!=LWY_VALUE_OK){{s=child.status;goto cleanup;}}\n result.field_{fi}=({ns}_presence){{LWY_VALUE_OK,tag==1,child.value}};\n"))?;
                } else {
                    self.code(format_args!(
                        " result.field_{fi}=({ns}_presence){{LWY_VALUE_OK,true,child.value}};\n"
                    ))?;
                }
            }
            self.c(" lwy_value_release(context,&payload); *output=result; return LWY_VALUE_OK;\ncleanup:\n lwy_value_release(context,&payload);\n")?;
            for (fi, _) in &public {
                self.code(format_args!(" if(result.field_{fi}.value.owner)lwy_value_release(context,&result.field_{fi}.value);\n"))?;
            }
            self.c(" return s;\n}\n")?;
        } else {
            self.c(" *output=result; return LWY_VALUE_OK;\n}\n")?;
        }
        Ok(())
    }
}
