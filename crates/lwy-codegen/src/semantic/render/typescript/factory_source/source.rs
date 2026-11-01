//! Real registered leaf factories. Every body calls its own scope-resolved port.
use super::super::{
    family_source::{self, LeafPort},
    role_ir::*,
    role_text,
    text::*,
    tokens::Tokens,
};
use super::{model::*, syntax::*};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(super) fn emit<'a, 'f: 'a>(
    input: &FactoryInput<'a, 'f>,
    hashes: &[super::private_hash::Node<'a, 'f>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(Vec<RoleIr<'a>>, TypeScriptDeclarationTextV1, u32), SourceTypeRenderErrorV1> {
    owner.admit_items(input.entries.len() as u64)?;
    let mut roles = Vec::new();
    if roles.try_reserve_exact(input.entries.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for entry in input.entries {
        owner.unit()?;
        roles.push(match entry.basis {
            FactoryEntryBasis::Binding { operation, .. } => {
                let mut actual = role_ir(operation, TargetConventionV1::Leaf, owner)?;
                actual.remove(0)
            }
            FactoryEntryBasis::TypeOperation(operation) => {
                type_operation_ir(&operation.signature, owner)?
            }
        });
    }
    let mut tokens = Tokens::new();
    let Some(type_label) = u32::try_from(input.entries.len())
        .ok()
        .and_then(|count| count.checked_mul(2))
        .and_then(|count| count.checked_add(1))
    else {
        return owner.reject(rejected(E::Limit));
    };
    if !input.omit_imports {
        imports(&mut tokens, input, owner)?;
        let mut private_types = false;
        for plan in input.native_members {
            owner.unit()?;
            private_types |= matches!(
                plan.recipe,
                super::super::native_members::NativeRecipe::Hash { .. }
            );
        }
        if private_types {
            tokens.syntax("type LwyInternalHasher=", owner)?;
            ids(
                &mut tokens,
                input.imports.runtime_namespace,
                "InternalHasherV1",
                owner,
            )?;
            tokens.syntax(";\n", owner)?;
        }
    }
    for token in input.type_source {
        tokens.push(*token, owner)?;
    }
    if input.shared_types.is_none() {
        family_source::declarations(&mut tokens, input.families, type_label, owner)?;
    }
    tokens.syntax("export interface ", owner)?;
    tokens.identifier(input.profile_name, owner)?;
    tokens.syntax(" {", owner)?;
    if let Some(shared) = input.shared_types {
        tokens.syntax("readonly owners:", owner)?;
        tokens.identifier(shared.owners, owner)?;
        tokens.syntax(";", owner)?;
    } else {
        family_source::profile(&mut tokens, input.families, owner)?;
        family_source::tuple_names(&mut tokens, input.families, owner)?;
    }
    tokens.syntax("readonly definitions:(representations:", owner)?;
    tokens.identifier(input.families.representations_name, owner)?;
    tokens.syntax(")=>{", owner)?;
    for (entry, role) in input.entries.iter().zip(&roles) {
        owner.unit()?;
        tokens.syntax("readonly ", owner)?;
        tokens.string(entry.member, owner)?;
        tokens.syntax(":", owner)?;
        tokens.syntax("Omit<", owner)?;
        if super::private_hash::is_hash(entry) {
            ids(
                &mut tokens,
                input.imports.runtime_namespace,
                "PrivateHashDefinitionV1",
                owner,
            )?;
            tokens.syntax("<", owner)?;
            let FactoryEntryBasis::TypeOperation(operation) = entry.basis else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            tokens.identifier(
                role_text::name(
                    &operation.signature.parameters[0].r#type,
                    input.types,
                    owner,
                )?,
                owner,
            )?;
            tokens.syntax(">", owner)?;
        } else {
            generic(&mut tokens, "LeafBodyDefinitionV1", role, input, owner)?;
        }
        tokens.syntax(
            if super::private_hash::is_hash(entry) {
                ",\"helpers\"|\"receiver\"|\"issuer\"|\"contribution\"|\"arguments\"|\"result\">;"
            } else {
                ",\"helpers\">;"
            },
            owner,
        )?;
    }
    tokens.syntax("};readonly helpers:(representations:", owner)?;
    tokens.identifier(input.families.representations_name, owner)?;
    tokens.syntax(")=>{", owner)?;
    for (entry, role) in input.entries.iter().zip(&roles) {
        if !matches!(entry.port, LeafPort::Profile) {
            continue;
        }
        owner.unit()?;
        tokens.syntax("readonly ", owner)?;
        tokens.string(entry.member, owner)?;
        tokens.syntax(":", owner)?;
        generic(&mut tokens, "LeafHelperBindingV1", role, input, owner)?;
        tokens.syntax(";", owner)?;
    }
    tokens.syntax("};}\nexport interface ", owner)?;
    tokens.identifier(input.entries_name, owner)?;
    tokens.syntax(" {", owner)?;
    for (entry, role) in input.entries.iter().zip(&roles) {
        owner.unit()?;
        // The actual compiler record retains private entries for the admitted
        // loader/member join. Its public declaration exposes only public APIs.
        if entry.basis.visibility() != TargetVisibilityV1::Public
            && !super::private_hash::is_hash(entry)
        {
            continue;
        }
        tokens.syntax("readonly ", owner)?;
        tokens.string(entry.member, owner)?;
        tokens.syntax(":", owner)?;
        registered(&mut tokens, entry, role, input, owner)?;
        tokens.syntax(";", owner)?;
    }
    tokens.syntax("}\n", owner)?;
    tokens.push(
        TypeScriptTokenV1::SpanStart {
            label: 0,
            origin: input.origin,
        },
        owner,
    )?;
    tokens.syntax("export function ", owner)?;
    tokens.identifier(&input.export.name, owner)?;
    tokens.syntax("(binder:", owner)?;
    ids(
        &mut tokens,
        input.imports.runtime_namespace,
        "GeneratedModuleBinderV1",
        owner,
    )?;
    tokens.syntax(
        if input.shared_types.is_some() {
            ",selection:"
        } else {
            ",profile:"
        },
        owner,
    )?;
    tokens.identifier(input.profile_name, owner)?;
    tokens.syntax("):", owner)?;
    ids(&mut tokens, input.imports.values_namespace, "Result", owner)?;
    tokens.syntax("<", owner)?;
    tokens.identifier(input.entries_name, owner)?;
    tokens.syntax(",", owner)?;
    ids(
        &mut tokens,
        input.imports.runtime_namespace,
        "GeneratedBindErrorV1",
        owner,
    )?;
    tokens.syntax(">{\n", owner)?;
    if input.shared_types.is_some() {
        tokens.syntax("if(selection.owners.binder!==binder)return ", owner)?;
        ids(&mut tokens, input.imports.values_namespace, "err", owner)?;
        tokens.syntax("(\"invalid_owners\");const profile=selection.owners.profile;const representations=selection.owners.representations;\n", owner)?;
        for ty in input.families.types {
            owner.unit()?;
            tokens.syntax("const ", owner)?;
            tokens.identifier(ty.binding, owner)?;
            tokens.syntax("={value:selection.owners.bindings[", owner)?;
            tokens.string(ty.name, owner)?;
            tokens.syntax("]};\n", owner)?;
        }
        for image in input.families.support {
            owner.unit()?;
            if matches!(
                image.kind,
                super::super::support_images::SupportKind::Metadata
                    | super::super::support_images::SupportKind::Alias(_)
            ) {
                continue;
            }
            tokens.syntax("const ", owner)?;
            tokens.identifier(&image.names.binding, owner)?;
            tokens.syntax("={value:selection.owners.bindings[", owner)?;
            tokens.string(&image.names.local, owner)?;
            tokens.syntax("]};\n", owner)?;
        }
        tokens.syntax("const definitions=selection.definitions(representations);const helpers=selection.helpers(representations);\n", owner)?;
    } else {
        family_source::registrations(&mut tokens, input.families, owner)?;
        tokens.syntax("const definitions=profile.definitions(representations);const helpers=profile.helpers(representations);\n",owner)?;
    }
    if !hashes.is_empty() {
        tokens.syntax("const lwyHashIssuer=binder.internalHasher();if(lwyHashIssuer.kind===\"err\")return lwyHashIssuer;\n",owner)?;
    }
    for (index, (entry, role)) in input.entries.iter().zip(&roles).enumerate() {
        owner.unit()?;
        let Ok(index) = u32::try_from(index) else {
            return owner.reject(rejected(E::Limit));
        };
        let Some(registration_label) = index.checked_mul(2).and_then(|n| n.checked_add(2)) else {
            return owner.reject(rejected(E::Limit));
        };
        let body_label = registration_label - 1;
        tokens.syntax("const ", owner)?;
        tokens.push(TypeScriptTokenV1::ParameterName(index), owner)?;
        tokens.syntax("=(()=>{const selectedDefinition=", owner)?;
        at(&mut tokens, "definitions", entry.member, owner)?;
        match entry.port {
            LeafPort::Native(index) => {
                tokens.syntax(";const selectedHelper=", owner)?;
                super::native_helper::emit(&mut tokens, input, index, owner)?;
                tokens.syntax(";if(selectedHelper.kind===\"err\")return selectedHelper;const helper=selectedHelper.value",owner)?;
            }
            LeafPort::Unit => {}
            LeafPort::Profile => {
                tokens.syntax(";const helper=", owner)?;
                at(&mut tokens, "helpers", entry.member, owner)?;
            }
            LeafPort::Family { ty, member } => {
                tokens.syntax(";const selectedHelper=", owner)?;
                let checked =
                    family_source::helper(&mut tokens, input.families, ty, member, owner)?;
                if checked {
                    tokens.syntax(";if(selectedHelper.kind===\"err\")return selectedHelper;const helper=selectedHelper.value",owner)?;
                } else {
                    tokens.syntax(";const helper=selectedHelper", owner)?;
                }
            }
        }
        if super::private_hash::is_hash(entry) {
            super::private_hash::definition(&mut tokens, input, entry, owner)?;
        } else {
            tokens.syntax(if matches!(entry.port, LeafPort::Unit) {
            ";const definition={...selectedDefinition,helpers:[]};const plan=binder.arguments(definition.arguments);if(plan.kind===\"err\")return plan;\n"
        } else {
            ";const definition={...selectedDefinition,helpers:[helper]};const plan=binder.arguments(definition.arguments);if(plan.kind===\"err\")return plan;\n"
        }, owner)?;
        }
        tokens.push(
            TypeScriptTokenV1::SpanStart {
                label: registration_label,
                origin: entry.origin,
            },
            owner,
        )?;
        tokens.syntax("return binder.", owner)?;
        tokens.syntax(
            if super::private_hash::is_hash(entry) {
                "privateHash"
            } else if is_release(entry) {
                "release"
            } else {
                "leaf"
            },
            owner,
        )?;
        tokens.syntax("<", owner)?;
        if super::private_hash::is_hash(entry) {
            let FactoryEntryBasis::TypeOperation(operation) = entry.basis else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            tokens.identifier(
                role_text::name(
                    &operation.signature.parameters[0].r#type,
                    input.types,
                    owner,
                )?,
                owner,
            )?;
        } else if is_release(entry) {
            let [ParameterIr::Source(parameter)] = role.parameters.as_slice() else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            tokens.identifier(
                role_text::name(&parameter.r#type, input.types, owner)?,
                owner,
            )?;
        } else {
            tuple(&mut tokens, role, input.types, owner)?;
        }
        if !super::private_hash::is_hash(entry) {
            tokens.syntax(",", owner)?;
            tokens.identifier(result(role, input.types, owner)?, owner)?;
        }
        tokens.syntax(">", owner)?;
        tokens.syntax("(definition,plan.value,", owner)?;
        if is_release(entry) {
            tokens.syntax("helper,", owner)?;
        }
        tokens.syntax(if matches!(entry.port, LeafPort::Unit) {
            "(scope)=>{\n"
        } else {
            "(scope)=>{const selected=scope.use(helper);if(selected.kind===\"err\")return selected;const invoke=selected.value;\n"
        }, owner)?;
        tokens.push(
            TypeScriptTokenV1::SpanStart {
                label: body_label,
                origin: entry.origin,
            },
            owner,
        )?;
        let body = if matches!(entry.port, LeafPort::Unit) {
            role_text::unit_tokens(
                &entry.implementation.name,
                input.imports.values_namespace,
                role,
                input.types,
                &input.imports.names,
                owner,
            )?
        } else if returns_unit_from_void(entry) {
            let ReturnIr::Call { result, .. } = &role.returns else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            super::unit::check(result, input, owner)?;
            role_text::void_unit_tokens(
                &entry.implementation.name,
                "invoke",
                input.imports.values_namespace,
                role,
                input.types,
                &input.imports.names,
                owner,
            )?
        } else {
            role_text::implementation_tokens(
                &entry.implementation.name,
                "invoke",
                role,
                input.types,
                &[],
                &input.imports.names,
                owner,
            )?
        };
        for token in body {
            tokens.push(token, owner)?;
        }
        tokens.push(TypeScriptTokenV1::SpanEnd(body_label), owner)?;
        tokens.syntax("return ", owner)?;
        ids(&mut tokens, input.imports.values_namespace, "ok", owner)?;
        tokens.syntax("(", owner)?;
        tokens.identifier(&entry.implementation.name, owner)?;
        tokens.syntax(");});", owner)?;
        tokens.push(TypeScriptTokenV1::SpanEnd(registration_label), owner)?;
        tokens.syntax("})();if(", owner)?;
        tokens.push(TypeScriptTokenV1::ParameterName(index), owner)?;
        tokens.syntax(".kind===\"err\")return ", owner)?;
        tokens.push(TypeScriptTokenV1::ParameterName(index), owner)?;
        tokens.syntax(";\n", owner)?;
    }
    super::private_hash::attachments(&mut tokens, input, hashes, owner)?;
    tokens.syntax("return ", owner)?;
    ids(&mut tokens, input.imports.values_namespace, "ok", owner)?;
    tokens.syntax("({", owner)?;
    for (index, entry) in input.entries.iter().enumerate() {
        owner.unit()?;
        if index != 0 {
            tokens.syntax(",", owner)?;
        }
        tokens.string(entry.member, owner)?;
        tokens.syntax(":", owner)?;
        let Ok(index) = u32::try_from(index) else {
            return owner.reject(rejected(E::Limit));
        };
        tokens.push(TypeScriptTokenV1::ParameterName(index), owner)?;
        tokens.syntax(".value", owner)?;
    }
    tokens.syntax("});}\n", owner)?;
    tokens.push(TypeScriptTokenV1::SpanEnd(0), owner)?;
    let tokens = tokens.finish();
    let text = emit_typescript_declaration_text_with_work_v1(
        &[TypeScriptDeclarationV1 {
            tokens: &tokens,
            origin: input.origin,
        }],
        owner,
    )?;
    Ok((roles, text, type_label))
}
