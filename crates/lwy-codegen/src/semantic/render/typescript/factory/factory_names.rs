//! Reserve emitted lexical names before any source or actual association is built.
use super::factory_source::FactoryInput;
use super::super::representation::{RootPayload, StorageIr, SumStorage};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    validate::*,
};
use std::cell::Cell;

pub(in crate::semantic::render::typescript) fn check(
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let request = owner.request();
    let collision = Cell::new(None);
    owner.with_wire(
        request,
        |k| {
            let mut private_hash = false;
            for plan in input.native_members {
                k.unit()?;
                private_hash |= matches!(
                    plan.recipe,
                    super::super::native_members::NativeRecipe::Hash { .. }
                );
            }
            let count = input
                .families
                .types
                .len()
                .checked_mul(3)
                .and_then(|n| {
                    input
                        .families
                        .support
                        .len()
                        .checked_mul(2)
                        .and_then(|support| n.checked_add(support))
                })
                .and_then(|n| n.checked_add(input.entries.len()))
                .and_then(|n| n.checked_add(if private_hash { 12 } else { 11 }))
                .ok_or(E::Limit)?;
            k.admit_items(count as u64).map_err(|_| E::Limit)?;
            let mut names = Vec::new();
            names.try_reserve_exact(count).map_err(|_| E::Limit)?;
            for name in [
                input.export.name.as_str(),
                input.profile_name,
                input.entries_name,
                input.imports.runtime_namespace,
                input.imports.values_namespace,
                input.imports.standard_namespace,
                input.imports.names.context,
                input.imports.names.call,
                input.imports.names.cleanup,
                input.imports.names.action,
                input.families.representations_name,
            ] {
                k.unit()?;
                names.push((name, input.origin));
            }
            if private_hash {
                names.push(("LwyInternalHasher", input.origin));
            }
            for ty in input.families.types {
                k.unit()?;
                names.push((ty.name, ty.source.origin));
                names.push((ty.binding, ty.source.origin));
                if matches!(
                    &ty.source.storage,
                    StorageIr::Root(
                        RootPayload::Record { .. }
                            | RootPayload::Newtype { .. }
                            | RootPayload::Enum { .. }
                            | RootPayload::Union { .. }
                            | RootPayload::Sum(SumStorage::Outcome { .. })
                    )
                ) {
                    names.push((ty.wrapper, ty.source.origin));
                }
            }
            for image in input.families.support {
                k.unit()?;
                names.push((image.names.local.as_str(), image.definition.origin));
                if !matches!(
                    image.kind,
                    super::super::support_images::SupportKind::Metadata
                        | super::super::support_images::SupportKind::Alias(_)
                ) {
                    names.push((image.names.binding.as_str(), image.definition.origin));
                }
            }
            for entry in input.entries {
                k.unit()?;
                names.push((entry.implementation.name.as_str(), entry.origin));
            }
            for (index, (name, origin)) in names.iter().enumerate() {
                k.unit()?;
                k.ident(name)?;
                for reserved in [
                    "binder",
                    "selection",
                    "profile",
                    "representations",
                    "lwyHashIssuer",
                    "attached",
                    "definitions",
                    "helpers",
                    "selectedDefinition",
                    "definition",
                    "selectedHelper",
                    "helper",
                    "plan",
                    "scope",
                    "selected",
                    "invoke",
                    "protocol",
                    "released",
                    "selectedCase",
                    "selectedRegex",
                    "storedRegex",
                    "Omit",
                ] {
                    if k.compare_bytes(name.as_bytes(), reserved.as_bytes())
                        .map_err(|_| E::Limit)?
                        .is_eq()
                    {
                        collision.set(Some((*origin, input.origin)));
                        return Err(E::DuplicateKey);
                    }
                }
                // Entry slots and ABI parameter names share the renderer's pN family.
                let mut bytes = name.bytes();
                let prefix = matches!(bytes.next(), Some(b'p' | b'q' | b'r'));
                let mut digits = 0usize;
                let mut all_digits = true;
                for byte in bytes {
                    k.unit()?;
                    digits += 1;
                    all_digits &= byte.is_ascii_digit();
                }
                if prefix && digits != 0 && all_digits {
                    collision.set(Some((*origin, input.origin)));
                    return Err(E::DuplicateKey);
                }
                for (previous, previous_origin) in &names[..index] {
                    k.unit()?;
                    if k.compare_bytes(name.as_bytes(), previous.as_bytes())
                        .map_err(|_| E::Limit)?
                        .is_eq()
                    {
                        collision.set(Some((*origin, *previous_origin)));
                        return Err(E::DuplicateKey);
                    }
                }
            }
            for (index, ty) in input.families.types.iter().enumerate() {
                k.unit()?;
                for previous in &input.families.types[..index] {
                    k.unit()?;
                    if ty.source.id == previous.source.id {
                        return Err(E::DuplicateKey);
                    }
                }
            }
            Ok(())
        },
        |error| {
            let mut rejection = RenderRejected {
                code: if error == E::Limit {
                    RenderRejectCode::Limit
                } else {
                    RenderRejectCode::NameCollision
                },
                issue: ValidationIssue::Name,
                diagnostics: vec![],
            };
            if let Some((origin, related)) = collision.get() {
                rejection.diagnostics.push(RenderDiagnostic {
                    code: "render.typescript.name_collision".into(),
                    severity: Severity::Error,
                    message: "Generated TypeScript names share a lexical binding".into(),
                    origin: Some(origin),
                    related: vec![related],
                });
            }
            rejection
        },
    )
}
