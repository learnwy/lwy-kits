//! Native build guards and opaque-handle export declarations/conversion checks.
use super::{context::*, emission::emit::Emitter, names};
use crate::semantic::{graph::*, request::*, validate::*};
impl Emitter<'_, '_> {
    pub(super) fn abi_guard(&mut self) -> Result<(), RenderRejected> {
        let a = &self.options.abi;
        let (architecture, os) = match a.target_triple.as_str() {
            "aarch64-apple-darwin" => (
                "defined(__aarch64__)",
                "defined(__APPLE__) && defined(__MACH__)",
            ),
            "x86_64-apple-darwin" => (
                "defined(__x86_64__)",
                "defined(__APPLE__) && defined(__MACH__)",
            ),
            "aarch64-unknown-linux-gnu" => (
                "defined(__aarch64__)",
                "defined(__linux__) && defined(__GLIBC__)",
            ),
            "x86_64-unknown-linux-gnu" => (
                "defined(__x86_64__)",
                "defined(__linux__) && defined(__GLIBC__)",
            ),
            _ => return Err(mismatch(ValidationIssue::Export)),
        };
        if a.pointer_bits != 64 || a.endianness != Endianness::Little {
            return Err(mismatch(ValidationIssue::Export));
        }
        self.decl(format_args!(
            "#if !({architecture}) || !({os})\n#error C target triple ABI mismatch\n#endif\n"
        ))?;
        Ok(())
    }
    pub(super) fn exports(&mut self) -> Result<(), RenderRejected> {
        let execution = names::token(&self.ns, "native.execution.context");
        if !self.valid.request().native_exports.is_empty() {
            self.api.execution_context = Some(execution.clone());
            self.decl(format_args!("/* LOWER/composition defines this explicit context and its lifecycle. */\ntypedef struct {execution} {execution};\n"))?;
        }
        for (index, export) in self.valid.request().native_exports.iter().enumerate() {
            self.ledger.charge(1)?;
            if export.abi != self.options.abi
                || !names::native_ident(&export.name)
                || export.name.starts_with("lwyg_")
                || export.name.starts_with("lwy_")
            {
                return Err(mismatch(ValidationIssue::Export));
            }
            let TypeShape::Callable(call) =
                &self.valid.node(export.callable).ok_or_else(missing)?.shape
            else {
                return Err(mismatch(ValidationIssue::Export));
            };
            if call.mode != CallMode::Sync
                || !call.effects.is_empty()
                || self.layouts.affine.contains(&call.returns)
                || call
                    .parameters
                    .iter()
                    .any(|p| self.layouts.affine.contains(&p.ty))
            {
                return Err(missing());
            }
            let validate = names::token(&self.ns, &format!("export.validation:{index}"));
            self.api.native_exports.push(super::CNativeExportApi {
                name: export.name.clone(),
                validate: validate.clone(),
            });
            self.decl(format_args!("/* Borrowed Value ABI1 handles; own parameters consume only in LOWER's body. No foreign unwind/longjmp. */\nlwy_value_status {}({execution} *execution",export.name))?;
            for (i, p) in call.parameters.iter().enumerate() {
                let qualifier = if p.ownership == Ownership::Own {
                    ""
                } else {
                    "const "
                };
                self.decl(format_args!(", {qualifier}lwy_value *arg{i}"))?;
            }
            self.h(", lwy_value *owned_result);\n")?;
            self.decl(format_args!(
                "lwy_value_status {validate}({}",
                self.context_params()
            ))?;
            self.code(format_args!(
                "lwy_value_status {validate}({}",
                self.context_params()
            ))?;
            for (i, _) in call.parameters.iter().enumerate() {
                self.decl(format_args!(", const lwy_value *arg{i}"))?;
                self.code(format_args!(", const lwy_value *arg{i}"))?;
            }
            self.h(");\n")?;
            self.c(") {\n")?;
            if call.parameters.is_empty() {
                self.c(" (void)context;\n")?;
            } else {
                self.c(" lwy_value_status s;\n")?;
            }
            for (i, p) in call.parameters.iter().enumerate() {
                self.use_helper(CHelperApi::Value, "lwy_value_check")?;
                let ty = self.type_expr(self.layouts.types[&p.ty]);
                self.code(format_args!(" if(!arg{i})return LWY_VALUE_INVALID;\n s=lwy_value_check(context,*arg{i},{ty});if(s!=LWY_VALUE_OK)return s;\n"))?;
            }
            self.c(" return LWY_VALUE_OK;\n}\n")?;
        }
        Ok(())
    }
}
