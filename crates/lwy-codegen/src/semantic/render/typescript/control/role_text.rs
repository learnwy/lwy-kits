//! Adapter declaration syntax comes from actual ABI IR and resolved local imports.
use super::role_ir::*;
use super::super::text::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::ControlTypeRoleV1,
    target_resource::TargetResourceReadErrorV1,
    target_types::TargetTypeRefV1,
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
#[cfg(test)]
use crate::semantic::{target_resource::SourceTargetWorkV1, target_types::TargetVisibilityV1};
/// Local names assigned by the import/type planner; strings are identifier tokens,
/// never target type expressions or source authority.
pub(in crate::semantic::render::typescript) struct TypeName<'a> {
    pub reference: &'a TargetTypeRefV1,
    pub local: &'a str,
}
pub(in crate::semantic::render::typescript) struct ControlName<'a> {
    pub role: ControlTypeRoleV1,
    pub local: &'a str,
}
pub(in crate::semantic::render::typescript) struct RuntimeNames<'a> {
    pub context: &'a str,
    pub call: &'a str,
    pub action: &'a str,
    pub cleanup: &'a str,
}
fn missing() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
fn limit() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn name<'r, 'a>(
    ty: &TargetTypeRefV1,
    names: &'a [TypeName<'a>],
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<&'a str, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let mut found = None;
            for candidate in names {
                k.unit()?;
                if k.equal(ty, candidate.reference)? {
                    if found.is_some() {
                        return Err(TargetResourceReadErrorV1::DuplicateKey);
                    }
                    found = Some(candidate.local);
                }
            }
            found.ok_or(TargetResourceReadErrorV1::MissingReference)
        },
        |_| missing(),
    )
}
fn control<'r, 'a>(
    role: ControlTypeRoleV1,
    names: &'a [ControlName<'a>],
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<&'a str, SourceTypeRenderErrorV1> {
    let mut found = None;
    for candidate in names {
        owner.unit()?;
        if candidate.role == role {
            if found.is_some() {
                return owner.reject(missing());
            }
            found = Some(candidate.local);
        }
    }
    match found {
        Some(value) => Ok(value),
        None => owner.reject(missing()),
    }
}
/// Emit a real context-first declaration. Type, control and runtime identifiers
/// have already been reserved/imported; the text sink still validates each token.
#[cfg(test)]
pub(in crate::semantic::render::typescript) fn declaration_tokens<'r, 'a>(
    symbol: &'a str,
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    controls: &'a [ControlName<'a>],
    runtime: &RuntimeNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    declaration_with_visibility(
        symbol,
        role,
        types,
        controls,
        runtime,
        TargetVisibilityV1::Public,
        owner,
    )
}
#[cfg(test)]
pub(in crate::semantic::render::typescript) fn declaration_with_visibility<'r, 'a>(
    symbol: &'a str,
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    controls: &'a [ControlName<'a>],
    runtime: &RuntimeNames<'a>,
    visibility: TargetVisibilityV1,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    role_tokens(
        symbol,
        role,
        types,
        controls,
        runtime,
        RoleForm::Declaration(visibility),
        owner,
    )
}
/// A body forwards to the exact function resolved for this consuming scope.
/// The callee is a local binding, never a runtime operation name or source text.
pub(in crate::semantic::render::typescript) fn implementation_tokens<'r, 'a>(
    symbol: &'a str,
    callee: &'a str,
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    controls: &'a [ControlName<'a>],
    runtime: &RuntimeNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    role_tokens(
        symbol,
        role,
        types,
        controls,
        runtime,
        RoleForm::Implementation(callee),
        owner,
    )
}
mod constructors;
pub(in crate::semantic::render::typescript) use constructors::{unit_tokens, void_unit_tokens};
#[derive(Clone, Copy)]
enum RoleForm<'a> {
    #[cfg(test)]
    Declaration(TargetVisibilityV1),
    Implementation(&'a str),
    VoidUnit {
        callee: &'a str,
        values: &'a str,
    },
    Unit {
        values: &'a str,
    },
}
fn role_tokens<'r, 'a>(
    symbol: &'a str,
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    controls: &'a [ControlName<'a>],
    runtime: &RuntimeNames<'a>,
    form: RoleForm<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    use TypeScriptKeywordV1 as K;
    use TypeScriptPunctuationV1 as P;
    use TypeScriptTokenV1 as T;
    owner.poll()?;
    let Some(capacity) = role
        .parameters
        .len()
        .checked_mul(8)
        .and_then(|n| n.checked_add(96))
    else {
        return owner.reject(limit());
    };
    owner.admit_items(capacity as u64)?;
    let mut tokens = Vec::new();
    if tokens.try_reserve_exact(capacity).is_err() {
        return owner.reject(limit());
    }
    #[cfg(test)]
    if matches!(form, RoleForm::Declaration(TargetVisibilityV1::Public)) {
        append(
            &mut tokens,
            [T::Keyword(K::Export), T::Punctuation(P::Space)],
            owner,
        )?;
    }
    #[cfg(test)]
    if matches!(form, RoleForm::Declaration(_)) {
        append(
            &mut tokens,
            [T::Keyword(K::Declare), T::Punctuation(P::Space)],
            owner,
        )?;
    }
    append(
        &mut tokens,
        [
            T::Keyword(K::Function),
            T::Punctuation(P::Space),
            T::Identifier(symbol),
            T::Punctuation(P::OpenParen),
            T::Identifier("c"),
            T::Punctuation(P::Colon),
            T::Identifier(runtime.context),
        ],
        owner,
    )?;
    for (index, parameter) in role.parameters.iter().enumerate() {
        owner.unit()?;
        let parameter_name = match parameter {
            ParameterIr::Source(p) => name(&p.r#type, types, owner)?,
            ParameterIr::HelperFrame => control(ControlTypeRoleV1::HelperFrame, controls, owner)?,
            ParameterIr::CallbackReturn => {
                control(ControlTypeRoleV1::CallbackReturn, controls, owner)?
            }
            ParameterIr::ResumeEvent => control(ControlTypeRoleV1::ResumeEvent, controls, owner)?,
            ParameterIr::CancellationAck => {
                control(ControlTypeRoleV1::CancellationAck, controls, owner)?
            }
            ParameterIr::Activation { .. } => {
                control(ControlTypeRoleV1::Activation, controls, owner)?
            }
        };
        let Ok(index) = u32::try_from(index) else {
            return owner.reject(limit());
        };
        append(
            &mut tokens,
            [
                T::Punctuation(P::Comma),
                T::ParameterName(index),
                T::Punctuation(P::Colon),
                T::Identifier(parameter_name),
            ],
            owner,
        )?;
    }
    append(
        &mut tokens,
        [T::Punctuation(P::CloseParen), T::Punctuation(P::Colon)],
        owner,
    )?;
    match &role.returns {
        ReturnIr::Call { result, .. } | ReturnIr::HelperStep { result, .. } => {
            append(
                &mut tokens,
                [
                    T::Identifier(runtime.call),
                    T::Punctuation(P::OpenAngle),
                    T::Identifier(name(result, types, owner)?),
                    T::Punctuation(P::CloseAngle),
                ],
                owner,
            )?;
            if matches!(role.returns, ReturnIr::HelperStep { .. }) {
                let request = control(ControlTypeRoleV1::CallbackRequest, controls, owner)?;
                append(
                    &mut tokens,
                    [
                        T::Punctuation(P::Union),
                        T::Punctuation(P::OpenBrace),
                        T::Keyword(K::Readonly),
                        T::Punctuation(P::Space),
                        T::Identifier("kind"),
                        T::Punctuation(P::Colon),
                        T::StringLiteral("invoke"),
                        T::Punctuation(P::Semicolon),
                        T::Keyword(K::Readonly),
                        T::Punctuation(P::Space),
                        T::Identifier("request"),
                        T::Punctuation(P::Colon),
                        T::Identifier(request),
                        T::Punctuation(P::CloseBrace),
                    ],
                    owner,
                )?;
            }
        }
        ReturnIr::FrameAction => append(&mut tokens, [T::Identifier(runtime.action)], owner)?,
        ReturnIr::CleanupStep => append(&mut tokens, [T::Identifier(runtime.cleanup)], owner)?,
    }
    match form {
        #[cfg(test)]
        RoleForm::Declaration(_) => append(
            &mut tokens,
            [T::Punctuation(P::Semicolon), T::Punctuation(P::Line)],
            owner,
        )?,
        RoleForm::Implementation(callee) => {
            append(
                &mut tokens,
                [
                    T::Punctuation(P::OpenBrace),
                    T::Keyword(K::Return),
                    T::Punctuation(P::Space),
                    T::Identifier(callee),
                    T::Punctuation(P::OpenParen),
                    T::Identifier("c"),
                ],
                owner,
            )?;
            for index in 0..role.parameters.len() {
                owner.unit()?;
                let Ok(index) = u32::try_from(index) else {
                    return owner.reject(limit());
                };
                append(
                    &mut tokens,
                    [T::Punctuation(P::Comma), T::ParameterName(index)],
                    owner,
                )?;
            }
            append(
                &mut tokens,
                [
                    T::Punctuation(P::CloseParen),
                    T::Punctuation(P::Semicolon),
                    T::Punctuation(P::CloseBrace),
                    T::Punctuation(P::Line),
                ],
                owner,
            )?;
        }
        RoleForm::Unit { values } => {
            append(
                &mut tokens,
                [
                    T::CompilerSyntax("{return "),
                    T::Identifier(values),
                    T::CompilerSyntax(".completed("),
                    T::Identifier(values),
                    T::CompilerSyntax(".UNIT);}\n"),
                ],
                owner,
            )?;
        }
        RoleForm::VoidUnit { callee, values } => {
            append(
                &mut tokens,
                [
                    T::CompilerSyntax("{const released="),
                    T::Identifier(callee),
                    T::CompilerSyntax("(c"),
                ],
                owner,
            )?;
            for (index, _) in role.parameters.iter().enumerate() {
                owner.unit()?;
                let Ok(index) = u32::try_from(index) else {
                    return owner.reject(limit());
                };
                append(
                    &mut tokens,
                    [T::Punctuation(P::Comma), T::ParameterName(index)],
                    owner,
                )?;
            }
            append(
                &mut tokens,
                [
                    T::CompilerSyntax(");return released.kind===\"halted\"?released:"),
                    T::Identifier(values),
                    T::CompilerSyntax(".completed("),
                    T::Identifier(values),
                    T::CompilerSyntax(".UNIT);}\n"),
                ],
                owner,
            )?;
        }
    }
    owner.poll()?;
    Ok(tokens)
}
fn append<'r, 'a, const N: usize>(
    tokens: &mut Vec<TypeScriptTokenV1<'a>>,
    values: [TypeScriptTokenV1<'a>; N],
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for token in values {
        owner.unit()?;
        tokens.push(token);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
