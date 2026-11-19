//! Emit actual role/control declarations from independent operation facts.
use super::super::super::{
    actual_control::*,
    actual_role::*,
    control_ir::*,
    control_text, role_ir,
    role_text::{self, ControlName},
    text::*,
};
use super::{error::rejected, model::*};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    symbol::*,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
};
fn role(body: &ControlBody<'_>) -> ControlTypeRoleV1 {
    match body {
        ControlBody::HelperFrame => ControlTypeRoleV1::HelperFrame,
        ControlBody::CallbackRequest(_) => ControlTypeRoleV1::CallbackRequest,
        ControlBody::CallbackReturn(_) => ControlTypeRoleV1::CallbackReturn,
        ControlBody::ResumeEvent(_) => ControlTypeRoleV1::ResumeEvent,
        ControlBody::CancellationAck => ControlTypeRoleV1::CancellationAck,
        ControlBody::Activation { .. } => ControlTypeRoleV1::Activation,
        ControlBody::CompletionSlot { .. } => ControlTypeRoleV1::CompletionSlot,
    }
}
pub(in crate::semantic::render::typescript) fn emit<'a, 'f: 'a>(
    input: &BindingBatchInput<'a, 'f>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<BindingBatch<'f>, SourceTypeRenderErrorV1> {
    owner.poll()?;
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            k.path(input.path)?;
            Ok(())
        },
        rejected,
    )?;
    let suffix = input
        .path
        .as_bytes()
        .get(input.path.len().saturating_sub(3)..)
        .unwrap_or_default();
    if !owner.compare_bytes(suffix, b".ts")?.is_eq() {
        return owner.reject(rejected(E::SymbolMismatch));
    }
    let roles = role_ir::role_ir(input.operation, input.convention, owner)?;
    if roles.len() != input.placements.len() {
        return owner.reject(rejected(E::SymbolMismatch));
    }
    let family = control_ir(input.operation, input.convention, owner)?;
    let controls_len = family.as_ref().map_or(0, |f| f.declarations.len());
    let Some(count) = roles.len().checked_add(controls_len) else {
        return owner.reject(rejected(E::Limit));
    };
    owner.admit_items(count as u64)?;
    let mut names = Vec::new();
    if names.try_reserve_exact(controls_len).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    if let Some(family) = &family {
        for declaration in &family.declarations {
            owner.unit()?;
            names.push(ControlName {
                role: role(&declaration.body),
                local: &declaration.target.name,
            });
        }
    }
    let mut tokens = Vec::new();
    let mut actual_roles = Vec::new();
    let mut symbols = Vec::new();
    let mut kinds = Vec::new();
    for capacity in [count, count, roles.len(), count] {
        owner.admit_items(capacity as u64)?;
    }
    if tokens.try_reserve_exact(count).is_err()
        || actual_roles.try_reserve_exact(roles.len()).is_err()
        || symbols.try_reserve_exact(count).is_err()
        || kinds.try_reserve_exact(count).is_err()
    {
        return owner.reject(rejected(E::Limit));
    }
    for (index, (ir, placement)) in roles.iter().zip(input.placements).enumerate() {
        owner.unit()?;
        if ir.role != placement.role {
            return owner.reject(rejected(E::SymbolMismatch));
        }
        tokens.push(role_text::declaration_with_visibility(
            &placement.target.name,
            ir,
            input.types,
            &names,
            input.runtime,
            input.operation.visibility,
            owner,
        )?);
        actual_roles.push(actual_role(ir, &placement.target, &placement.abi, owner)?);
        symbols.push(owner.with_wire(
            request,
            |k| {
                Ok(EmittedSymbol {
                    module: k.copy(&placement.target.module)?,
                    name: k.copy(&placement.target.name)?,
                    artifact: k.copy(input.path)?,
                })
            },
            rejected,
        )?);
        kinds.push(DeclarationKind::Role(index));
    }
    let actual_control = if let Some(family) = &family {
        let Some(frame) = input.frame else {
            return owner.reject(rejected(E::MissingReference));
        };
        let ports = control_text::ControlTextNames {
            frame,
            call: input.runtime.call,
        };
        for declaration in &family.declarations {
            owner.unit()?;
            tokens.push(control_text::declaration_tokens(
                declaration,
                input.types,
                &ports,
                owner,
            )?);
            symbols.push(owner.with_wire(
                request,
                |k| {
                    Ok(EmittedSymbol {
                        module: k.copy(&declaration.target.module)?,
                        name: k.copy(&declaration.target.name)?,
                        artifact: k.copy(input.path)?,
                    })
                },
                rejected,
            )?);
            kinds.push(DeclarationKind::Control(role(&declaration.body)));
        }
        Some(actual_control(family, owner)?)
    } else {
        None
    };
    let prefix = super::super::super::tokens::module_prefix(input.imports, owner)?;
    let imports = 1;
    let Some(declarations_len) = count.checked_add(imports) else {
        return owner.reject(rejected(E::Limit));
    };
    owner.admit_items(declarations_len as u64)?;
    let mut declarations = Vec::new();
    if declarations.try_reserve_exact(declarations_len).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    declarations.push(TypeScriptDeclarationV1 {
        tokens: &prefix,
        origin: input.origin,
    });
    for tokens in &tokens {
        owner.unit()?;
        declarations.push(TypeScriptDeclarationV1 {
            tokens,
            origin: input.origin,
        });
    }
    let text = emit_typescript_declaration_text_with_work_v1(&declarations, owner)?;
    drop(declarations);
    drop(tokens);
    drop(names);
    drop(family);
    drop(roles);
    let digest = owner.digest(&text.bytes)?;
    let file = owner.with_wire(
        request,
        |k| {
            k.admit_items(1).map_err(|_| E::Limit)?;
            let mut origin_ids = Vec::new();
            origin_ids.try_reserve_exact(1).map_err(|_| E::Limit)?;
            origin_ids.push(input.origin);
            let mut media_type = String::new();
            k.admit_items(15).map_err(|_| E::Limit)?;
            media_type.try_reserve_exact(15).map_err(|_| E::Limit)?;
            for scalar in "text/typescript".chars() {
                k.unit()?;
                media_type.push(scalar);
            }
            Ok(ArtifactFile {
                path: k.copy(input.path)?,
                kind: ArtifactKind::Header,
                bytes: text.bytes,
                content: digest,
                media_type,
                origin_ids,
            })
        },
        rejected,
    )?;
    owner.admit_items(count as u64)?;
    let mut spans = Vec::new();
    if spans.try_reserve_exact(count).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for ((symbol, kind), span) in symbols
        .into_iter()
        .zip(kinds)
        .zip(text.spans.into_iter().skip(imports))
    {
        owner.unit()?;
        spans.push(DeclarationSpan { symbol, span, kind });
    }
    owner.poll()?;
    Ok(BindingBatch {
        file,
        declarations: BindingDeclarations {
            key: input.operation.key,
            roles: actual_roles,
            control: actual_control,
            spans,
        },
    })
}
