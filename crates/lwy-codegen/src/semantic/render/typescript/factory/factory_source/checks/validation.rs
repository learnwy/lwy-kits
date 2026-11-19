//! Real registered leaf factories. Every body calls its own scope-resolved port.
use crate::semantic::render::typescript::factory::factory_source::{model::*, syntax::rejected};
use crate::semantic::render::typescript::family_source::{self, LeafPort};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(in crate::semantic::render::typescript::factory::factory_source) fn check(
    input: &FactoryInput<'_, '_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    owner.poll()?;
    crate::semantic::render::typescript::factory_names::check(input, owner)?;
    for entry in input.entries {
        owner.unit()?;
        if let LeafPort::Native(index) = entry.port {
            let Some(plan) = input.native_members.get(index) else {
                return owner.reject(rejected(E::MissingReference));
            };
            let FactoryEntryBasis::TypeOperation(operation) = entry.basis else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            let helper = entry.adapters.direct_helper()?;
            if let crate::semantic::render::typescript::native_members::NativeRecipe::Hash {
                registration,
                ..
            } = plan.recipe
            {
                owner.with_wire(
                    owner.request(),
                    |k| {
                        if k.equal(
                            registration,
                            entry
                                .adapters
                                .direct_wrapper()
                                .map_err(|_| E::HelperMismatch)?
                                .binding,
                        )? {
                            Ok(())
                        } else {
                            Err(E::HelperMismatch)
                        }
                    },
                    rejected,
                )?;
            }
            crate::semantic::render::typescript::native_members::check_representations(
                plan,
                entry.adapters.direct_wrapper()?,
                owner,
            )?;
            crate::semantic::render::typescript::native_members::check_representations(
                plan, helper, owner,
            )?;
            owner.with_wire(
                owner.request(),
                |k| {
                    if plan.receiver != operation.type_id
                        || plan.role() != operation.role
                        || operation.member.is_some()
                        || !k.equal(&operation.signature, plan.signature.read())?
                        || !k.equal(helper.binding, plan.helper)?
                    {
                        return Err(E::ProjectionMismatch);
                    }
                    Ok(())
                },
                rejected,
            )?;
        }
        if matches!(entry.port, LeafPort::Unit) {
            let FactoryEntryBasis::TypeOperation(operation) = entry.basis else {
                return owner.reject(rejected(E::ProjectionMismatch));
            };
            super::unit::constructor(operation, input, owner)?;
        }
        let parameters = match entry.basis {
            FactoryEntryBasis::TypeOperation(operation)
            | FactoryEntryBasis::CodecOperation(operation, _) => {
                operation.signature.parameters.as_slice()
            }
            FactoryEntryBasis::Binding { operation, .. } => operation.parameters,
        };
        for parameter in parameters {
            for image in input.families.support {
                owner.unit()?;
                if image.kind.is_result_only()
                    && owner.with_wire(
                        owner.request(),
                        |k| k.equal(&parameter.r#type, &image.definition.reference),
                        rejected,
                    )?
                {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
            }
        }
        if let (FactoryEntryBasis::TypeOperation(operation), LeafPort::Family { ty, member }) =
            (entry.basis, entry.port)
        {
            family_source::check_operation(input.families, ty, member, operation, owner)?;
            super::member_signature::check(input, ty, member, operation, owner)?;
        }
    }
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            k.path(input.path)?;
            if input.export.kind != TargetSymbolKindV1::Function {
                return Err(E::SymbolMismatch);
            }
            for package in [
                input.imports.runtime,
                input.imports.values,
                input.imports.standard,
                &input.export.package,
            ] {
                if package.ecosystem != PackageEcosystemV1::Npm {
                    return Err(E::HelperMismatch);
                }
            }
            if !k
                .compare_bytes(
                    input.imports.runtime.public_entry.as_bytes(),
                    b"@learnwy/app-core/runtime",
                )
                .map_err(|_| E::Limit)?
                .is_eq()
                || !k
                    .compare_bytes(
                        input.imports.values.public_entry.as_bytes(),
                        b"@learnwy/app-core/values",
                    )
                    .map_err(|_| E::Limit)?
                    .is_eq()
                || !k.equal(
                    &input.imports.runtime.identity,
                    &input.imports.values.identity,
                )?
                || !k.equal(
                    &input.imports.runtime.version,
                    &input.imports.values.version,
                )?
                || !k.equal(
                    &input.imports.runtime.content,
                    &input.imports.values.content,
                )?
                || !k
                    .compare_bytes(
                        input.imports.standard.public_entry.as_bytes(),
                        b"@learnwy/app-core/std",
                    )
                    .map_err(|_| E::Limit)?
                    .is_eq()
                || !k.equal(
                    &input.imports.runtime.identity,
                    &input.imports.standard.identity,
                )?
                || !k.equal(
                    &input.imports.runtime.version,
                    &input.imports.standard.version,
                )?
                || !k.equal(
                    &input.imports.runtime.content,
                    &input.imports.standard.content,
                )?
            {
                return Err(E::HelperMismatch);
            }
            for (actual, expected) in [
                (
                    input.families.namespaces.runtime,
                    input.imports.runtime_namespace,
                ),
                (
                    input.families.namespaces.values,
                    input.imports.values_namespace,
                ),
                (
                    input.families.namespaces.standard,
                    input.imports.standard_namespace,
                ),
            ] {
                if !k
                    .compare_bytes(actual.as_bytes(), expected.as_bytes())
                    .map_err(|_| E::Limit)?
                    .is_eq()
                {
                    return Err(E::HelperMismatch);
                }
            }
            for (index, entry) in input.entries.iter().enumerate() {
                k.unit()?;
                let helper_count = if matches!(entry.port, LeafPort::Unit) {
                    0
                } else {
                    1
                };
                if match entry.adapters {
                    EmittedPorts::Direct { helpers, .. } => helpers.len() != helper_count,
                    EmittedPorts::V2 { helpers, .. } => helpers.len() != helper_count,
                } {
                    return Err(E::HelperMismatch);
                }
                k.ident(entry.member)?;
                let compiler_package = match entry.basis {
                    FactoryEntryBasis::Binding {
                        operation,
                        compiler,
                    } => {
                        if compiler.role != BindingRoleKindV1::Call {
                            return Err(E::ProjectionMismatch);
                        }
                        if operation.runtime_required
                            || operation.accepts_callable
                            || operation.control.is_some()
                        {
                            return Err(E::ProjectionMismatch);
                        }
                        &compiler.target.package
                    }
                    FactoryEntryBasis::TypeOperation(operation)
                    | FactoryEntryBasis::CodecOperation(operation, _) => {
                        if !k.equal(&operation.target.artifact, input.path)? {
                            return Err(E::SymbolMismatch);
                        }
                        &input.export.package
                    }
                };
                if entry.implementation.kind != TargetSymbolKindV1::Function
                    || !k.equal(&entry.implementation.package, &input.export.package)?
                    || !k.equal(&entry.implementation.module, &input.export.module)?
                    || !k.equal(compiler_package, &input.export.package)?
                {
                    return Err(E::SymbolMismatch);
                }
                let (module, name) = match entry.basis {
                    FactoryEntryBasis::Binding { compiler, .. } => {
                        (&compiler.target.module, &compiler.target.name)
                    }
                    FactoryEntryBasis::TypeOperation(operation)
                    | FactoryEntryBasis::CodecOperation(operation, _) => {
                        (&operation.target.module, &operation.target.name)
                    }
                };
                if !k.equal(module, &input.export.module)?
                    || !k
                        .compare_bytes(name.as_bytes(), entry.member.as_bytes())
                        .map_err(|_| E::Limit)?
                        .is_eq()
                {
                    return Err(E::SymbolMismatch);
                }
                for previous in &input.entries[..index] {
                    k.unit()?;
                    // A returned member is an actual fixed property, never dispatch text.
                    if k.compare_bytes(entry.member.as_bytes(), previous.member.as_bytes())
                        .map_err(|_| E::Limit)?
                        .is_eq()
                        || k.equal(entry.implementation, previous.implementation)?
                    {
                        return Err(E::DuplicateKey);
                    }
                }
            }
            for name in input.types {
                k.unit()?;
                let TargetTypeRefV1::Graph(id) = name.reference else {
                    continue;
                };
                let mut found = false;
                for ty in input.families.types {
                    k.unit()?;
                    if ty.source.id == *id {
                        found = true;
                        if !k
                            .compare_bytes(name.local.as_bytes(), ty.name.as_bytes())
                            .map_err(|_| E::Limit)?
                            .is_eq()
                        {
                            return Err(E::SymbolMismatch);
                        }
                    }
                }
                if !found {
                    return Err(E::MissingReference);
                }
            }
            Ok(())
        },
        rejected,
    )?;
    Ok(())
}
