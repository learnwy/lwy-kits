//! Flat syntax storage grows only after metered capacity admission.
use super::text::TypeScriptTokenV1;
use crate::semantic::{render_control::SourceTypeRenderErrorV1, validate::*};
pub(in crate::semantic::render::typescript) struct Tokens<'a>(Vec<TypeScriptTokenV1<'a>>);
/// Keep non-exported ambient declarations local even in an import-free module.
#[cfg(test)]
pub(in crate::semantic::render::typescript) fn module_prefix<'r, 'a>(
    imports: &[TypeScriptTokenV1<'a>],
    owner: &mut impl super::super::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    let mut tokens = Tokens::new();
    tokens.syntax("export {};\n", owner)?;
    for token in imports {
        tokens.push(*token, owner)?;
    }
    Ok(tokens.finish())
}
impl<'a> Tokens<'a> {
    pub(in crate::semantic::render::typescript) fn new() -> Self {
        Self(Vec::new())
    }
    pub(in crate::semantic::render::typescript) fn push<'r>(
        &mut self,
        token: TypeScriptTokenV1<'a>,
        owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        owner.unit()?;
        if self.0.len() == self.0.capacity() {
            let Some(next) = self.0.len().checked_add(32) else {
                return owner.reject(limit());
            };
            owner.admit_items(next as u64)?;
            for _ in &self.0 {
                owner.unit()?;
            }
            if self.0.try_reserve_exact(32).is_err() {
                return owner.reject(limit());
            }
        }
        self.0.push(token);
        Ok(())
    }
    #[cfg(test)]
    pub(in crate::semantic::render::typescript) fn extend<'r, const N: usize>(
        &mut self,
        tokens: [TypeScriptTokenV1<'a>; N],
        owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        for token in tokens {
            self.push(token, owner)?;
        }
        Ok(())
    }
    pub(in crate::semantic::render::typescript) fn finish(self) -> Vec<TypeScriptTokenV1<'a>> {
        self.0
    }
    pub(in crate::semantic::render::typescript) fn syntax<'r>(
        &mut self,
        syntax: &'static str,
        owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.push(TypeScriptTokenV1::CompilerSyntax(syntax), owner)
    }
    pub(in crate::semantic::render::typescript) fn identifier<'r>(
        &mut self,
        name: &'a str,
        owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.push(TypeScriptTokenV1::Identifier(name), owner)
    }
    pub(in crate::semantic::render::typescript) fn string<'r>(
        &mut self,
        value: &'a str,
        owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        self.push(TypeScriptTokenV1::StringLiteral(value), owner)
    }
}
fn limit() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}
