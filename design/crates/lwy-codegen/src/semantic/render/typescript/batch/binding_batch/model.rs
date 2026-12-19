//! Actual declaration facts remain owned after package fragments are adopted.
use super::super::super::{
    actual_control::ActualControl,
    actual_role::ActualRole,
    role_text::{RuntimeNames, TypeName},
    text::{TypeScriptDeclarationSpanV1, TypeScriptTokenV1},
};
use super::error::rejected;
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    symbol::*,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(in crate::semantic::render::typescript) struct BindingBatchInput<'a, 'f> {
    pub operation: &'f BindingOperationInputV1<'f>,
    pub convention: TargetConventionV1,
    /// Placement/ABI only. The signatures of these candidates are never copied.
    pub placements: &'a [BindingRoleV1],
    pub origin: OriginId,
    pub path: &'a String,
    pub types: &'a [TypeName<'a>],
    pub runtime: &'a RuntimeNames<'a>,
    pub frame: Option<&'a str>,
    pub imports: &'a [TypeScriptTokenV1<'a>],
}
pub(in crate::semantic::render::typescript) enum DeclarationKind {
    Role(usize),
    Control(ControlTypeRoleV1),
}
pub(in crate::semantic::render::typescript) struct DeclarationSpan {
    pub(in crate::semantic::render::typescript) symbol: EmittedSymbol,
    pub(in crate::semantic::render::typescript) span: TypeScriptDeclarationSpanV1,
    pub(in crate::semantic::render::typescript) kind: DeclarationKind,
}
/// Owns actual declaration facts until S7 has consumed their borrowed records.
pub(in crate::semantic::render::typescript) struct BindingBatch<'a> {
    pub file: ArtifactFile,
    pub(in crate::semantic::render::typescript) declarations: BindingDeclarations<'a>,
}
/// Declaration facts outlive fragment byte adoption. The package owns one real
/// joined file; finalization borrows these facts without copying that whole file
/// once per binding operation.
pub(in crate::semantic::render::typescript) struct BindingDeclarations<'a> {
    pub(in crate::semantic::render::typescript) key: &'a ConcreteBindingKeyV1,
    pub(in crate::semantic::render::typescript) roles: Vec<ActualRole>,
    pub(in crate::semantic::render::typescript) control: Option<ActualControl>,
    pub(in crate::semantic::render::typescript) spans: Vec<DeclarationSpan>,
}
impl<'a> BindingBatch<'a> {
    pub(in crate::semantic::render::typescript) fn into_parts(
        self,
    ) -> (ArtifactFile, BindingDeclarations<'a>) {
        (self.file, self.declarations)
    }
    #[cfg(test)]
    pub(in crate::semantic::render::typescript) fn records<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<BindingArtifactInputV1<'s>>, SourceTypeRenderErrorV1> {
        self.declarations.records(owner)
    }
}
impl BindingDeclarations<'_> {
    pub(in crate::semantic::render::typescript) fn place(
        &mut self,
        index: usize,
        artifact: &String,
        span: &crate::semantic::request::ByteRange,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        let request = owner.request();
        let path = owner.with_wire(request, |k| k.copy(artifact), rejected)?;
        let Some(declaration) = self.spans.get_mut(index) else {
            return owner.reject(rejected(E::MissingReference));
        };
        declaration.symbol.artifact = path;
        declaration.span.start = span.start;
        declaration.span.end = span.end;
        owner.poll()
    }
    pub(in crate::semantic::render::typescript) fn declaration_count(&self) -> usize {
        self.spans.len()
    }
    pub(in crate::semantic::render::typescript) fn records<'a>(
        &'a self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<BindingArtifactInputV1<'a>>, SourceTypeRenderErrorV1> {
        owner.admit_items(self.spans.len() as u64)?;
        let mut records = Vec::new();
        if records.try_reserve_exact(self.spans.len()).is_err() {
            return owner.reject(rejected(E::Limit));
        }
        for item in &self.spans {
            owner.unit()?;
            let (package, declaration) = match item.kind {
                DeclarationKind::Role(index) => {
                    let role = self.roles[index].declaration();
                    (
                        &role.target.package,
                        BindingArtifactDeclarationV1::Role(role),
                    )
                }
                DeclarationKind::Control(role) => {
                    let Some(control) = &self.control else {
                        return owner.reject(rejected(E::MissingReference));
                    };
                    let plan = control.declaration();
                    let mut target = None;
                    for ty in &plan.types {
                        owner.unit()?;
                        if ty.role == role {
                            target = Some(&ty.target);
                        }
                    }
                    let Some(target) = target else {
                        return owner.reject(rejected(E::MissingReference));
                    };
                    (
                        &target.package,
                        BindingArtifactDeclarationV1::Control {
                            key: self.key,
                            role,
                            plan,
                        },
                    )
                }
            };
            records.push(BindingArtifactInputV1 {
                package,
                declaration,
                symbol: &item.symbol,
                declaration_start: item.span.start,
                declaration_end: item.span.end,
                origin: item.span.origin,
            });
        }
        owner.poll()?;
        Ok(records)
    }
}
