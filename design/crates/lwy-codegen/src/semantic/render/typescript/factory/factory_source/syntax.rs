//! Real registered leaf factories. Every body calls its own scope-resolved port.
use super::super::super::text::TypeScriptTokenV1;
use super::super::super::{
    role_ir::*,
    role_text::{self, TypeName},
    tokens::Tokens,
};
use super::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    validate::*,
};
pub(in crate::semantic::render::typescript) fn rejected(error: E) -> RenderRejected {
    RenderRejected {
        code: if error == E::Limit {
            RenderRejectCode::Limit
        } else {
            RenderRejectCode::ContractMismatch
        },
        issue: ValidationIssue::Symbol,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn ids<'a>(
    tokens: &mut Tokens<'a>,
    namespace: &'a str,
    name: &'a str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(namespace, owner)?;
    tokens.syntax(".", owner)?;
    tokens.identifier(name, owner)
}
pub(in crate::semantic::render::typescript) fn at<'a>(
    tokens: &mut Tokens<'a>,
    base: &'static str,
    member: &'a str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax(base, owner)?;
    tokens.syntax("[", owner)?;
    tokens.string(member, owner)?;
    tokens.syntax("]", owner)
}
pub(in crate::semantic::render::typescript) fn tuple<'a>(
    tokens: &mut Tokens<'a>,
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.syntax("readonly [", owner)?;
    for (index, parameter) in role.parameters.iter().enumerate() {
        owner.unit()?;
        let ParameterIr::Source(parameter) = parameter else {
            return owner.reject(rejected(E::ProjectionMismatch));
        };
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.identifier(role_text::name(&parameter.r#type, types, owner)?, owner)?;
    }
    tokens.syntax("]", owner)
}
pub(in crate::semantic::render::typescript) fn result<'a>(
    role: &RoleIr<'a>,
    types: &'a [TypeName<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<&'a str, SourceTypeRenderErrorV1> {
    let ReturnIr::Call { result, .. } = &role.returns else {
        return owner.reject(rejected(E::ProjectionMismatch));
    };
    role_text::name(result, types, owner)
}
pub(in crate::semantic::render::typescript) fn generic<'a, 'f: 'a>(
    tokens: &mut Tokens<'a>,
    kind: &'static str,
    role: &RoleIr<'a>,
    input: &FactoryInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    ids(tokens, input.imports.runtime_namespace, kind, owner)?;
    tokens.syntax("<", owner)?;
    tuple(tokens, role, input.types, owner)?;
    tokens.syntax(",", owner)?;
    tokens.identifier(result(role, input.types, owner)?, owner)?;
    tokens.syntax(">", owner)
}
pub(in crate::semantic::render::typescript) fn imports<'a, 'f: 'a>(
    tokens: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for (namespace, package) in [
        (input.imports.runtime_namespace, input.imports.runtime),
        (input.imports.values_namespace, input.imports.values),
        (input.imports.standard_namespace, input.imports.standard),
    ] {
        if package.public_entry == "@learnwy/app-core/runtime" {
            tokens.push(TypeScriptTokenV1::CodecImport { namespace }, owner)?;
            continue;
        }
        tokens.syntax("import * as ", owner)?;
        tokens.identifier(namespace, owner)?;
        tokens.syntax(" from ", owner)?;
        tokens.string(&package.public_entry, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    if let Some(shared) = input.shared_types {
        tokens.syntax("import type {", owner)?;
        tokens.identifier(shared.owners, owner)?;
        tokens.syntax(",", owner)?;
        tokens.identifier(input.families.representations_name, owner)?;
        for ty in input.types {
            owner.unit()?;
            if private_hasher(input, ty, owner)? {
                continue;
            }
            tokens.syntax(",", owner)?;
            tokens.identifier(ty.local, owner)?;
        }
        tokens.syntax("} from ", owner)?;
        tokens.string(shared.module, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    for (export, local, package) in [
        (
            "CallContextV1",
            input.imports.names.context,
            input.imports.runtime,
        ),
        (
            "CleanupStep",
            input.imports.names.cleanup,
            input.imports.runtime,
        ),
        (
            "FrameAction",
            input.imports.names.action,
            input.imports.runtime,
        ),
        ("Call", input.imports.names.call, input.imports.values),
    ] {
        tokens.syntax("import type {", owner)?;
        tokens.identifier(export, owner)?;
        tokens.syntax(" as ", owner)?;
        tokens.identifier(local, owner)?;
        tokens.syntax("} from ", owner)?;
        tokens.string(&package.public_entry, owner)?;
        tokens.syntax(";\n", owner)?;
    }
    Ok(())
}

pub(in crate::semantic::render::typescript) fn private_hasher(
    input: &FactoryInput<'_, '_>,
    ty: &TypeName<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    let mut found = false;
    for plan in input.native_members {
        owner.unit()?;
        if let super::super::super::native_members::NativeRecipe::Hash { hasher, .. } = plan.recipe
        {
            found |=
                owner.with_wire(owner.request(), |k| k.equal(ty.reference, hasher), rejected)?;
        }
    }
    Ok(found)
}

/// The registered release retains both the Source result and the owner's retirement facet.
pub(in crate::semantic::render::typescript) fn registered<'a, 'f: 'a>(
    tokens: &mut Tokens<'a>,
    entry: &LeafFactoryEntry<'a, 'f>,
    role: &RoleIr<'a>,
    input: &FactoryInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if crate::semantic::render::typescript::factory::factory_source::emit::private_hash::is_hash(
        entry,
    ) {
        return crate::semantic::render::typescript::factory::factory_source::emit::private_hash::registered(
            tokens, input, entry, owner,
        );
    }
    if !is_release(entry) {
        return generic(tokens, "RegisteredLeafV1", role, input, owner);
    }
    let [ParameterIr::Source(parameter)] = role.parameters.as_slice() else {
        return owner.reject(rejected(E::ProjectionMismatch));
    };
    ids(
        tokens,
        input.imports.runtime_namespace,
        "RegisteredReleaseV1",
        owner,
    )?;
    tokens.syntax("<", owner)?;
    tokens.identifier(
        role_text::name(&parameter.r#type, input.types, owner)?,
        owner,
    )?;
    tokens.syntax(",", owner)?;
    tokens.identifier(result(role, input.types, owner)?, owner)?;
    tokens.syntax(">", owner)
}
pub(in crate::semantic::render::typescript) fn is_release(
    entry: &LeafFactoryEntry<'_, '_>,
) -> bool {
    matches!(
        entry.port,
        super::super::super::family_source::LeafPort::Family {
            member: super::super::super::family_source::FamilyMember::Release,
            ..
        }
    )
}

pub(in crate::semantic::render::typescript) fn returns_unit_from_void(
    entry: &LeafFactoryEntry<'_, '_>,
) -> bool {
    if crate::semantic::render::typescript::factory::factory_source::emit::private_hash::is_hash(
        entry,
    ) {
        return true;
    }
    matches!(
        entry.port,
        super::super::super::family_source::LeafPort::Family {
            member: super::super::super::family_source::FamilyMember::Release
                | super::super::super::family_source::FamilyMember::Hash,
            ..
        }
    )
}
