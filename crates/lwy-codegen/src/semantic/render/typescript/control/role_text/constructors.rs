//! Owned return adapters preserve actual core Unit and terminal results.
use super::*;
/// Native void helpers retain every argument and map only completion to Source Unit.
/// The original scope-resolved call owns all lifetime, hash and stop behavior.
pub(in crate::semantic::render::typescript) fn void_unit_tokens<'r, 'a>(
    symbol: &'a str,
    callee: &'a str,
    values: &'a str,
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    runtime: &RuntimeNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    if !matches!(role.returns, ReturnIr::Call { .. }) {
        return owner.reject(missing());
    }
    for parameter in &role.parameters {
        owner.unit()?;
        if !matches!(parameter, ParameterIr::Source(_)) {
            return owner.reject(missing());
        }
    }
    if role.parameters.is_empty() {
        return owner.reject(missing());
    }
    role_tokens(
        symbol,
        role,
        types,
        &[],
        runtime,
        RoleForm::VoidUnit { callee, values },
        owner,
    )
}

pub(in crate::semantic::render::typescript) fn unit_tokens<'r, 'a>(
    symbol: &'a str,
    values: &'a str,
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    runtime: &RuntimeNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<TypeScriptTokenV1<'a>>, SourceTypeRenderErrorV1> {
    if !role.parameters.is_empty() || !matches!(role.returns, ReturnIr::Call { .. }) {
        return owner.reject(missing());
    }
    role_tokens(
        symbol,
        role,
        types,
        &[],
        runtime,
        RoleForm::Unit { values },
        owner,
    )
}
