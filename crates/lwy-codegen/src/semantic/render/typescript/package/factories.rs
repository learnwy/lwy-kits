//! Emit the canonical owners once and every selected factory from original inputs.
use super::super::{
    factory_source::*,
    family_source::FamilyInput,
    generated_completion::FactoryEmission,
    names::{self, GraphName},
    native_types::*,
    representation::TypeIr,
    role_text::{RuntimeNames, TypeName},
    tokens::Tokens,
};
use super::{canonical, factory_entries, imports, model::*, placements};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};

pub(super) fn emit<'f>(
    prepared: &PreparedTargetBindingV1<'_>,
    context: &TargetBindingPreContextV1<'f>,
    body: &'f GeneratedBodyPreInputsV1<'f>,
    ir: &[TypeIr<'_>],
    graph: &[GraphName],
    draft: &mut Draft,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<FactoryEmission<'f>>, SourceTypeRenderErrorV1> {
    let selected = prepared.read_with_work(owner)?;
    let mut family_names = reserve(ir.len(), owner)?;
    let request = owner.request();
    for (index, _) in ir.iter().enumerate() {
        owner.unit()?;
        family_names.push(owner.with_wire(
            request,
            |k| {
                Ok((
                    names::indexed("lwyBinding", index, k)?,
                    names::indexed("lwyWrapper", index, k)?,
                ))
            },
            rejected,
        )?);
    }
    let mut native = reserve(ir.len(), owner)?;
    let mut references = reserve(ir.len(), owner)?;
    for (ty, (binding, wrapper)) in ir.iter().zip(&family_names) {
        owner.unit()?;
        let mut name = None;
        for candidate in graph {
            owner.unit()?;
            if candidate.id == ty.id {
                name = Some(candidate);
            }
        }
        let Some(name) = name else {
            return owner.reject(rejected(E::MissingReference));
        };
        native.push(NativeType {
            source: ty,
            name: &name.local,
            binding,
            wrapper,
        });
        references.push(TargetTypeRefV1::Graph(ty.id));
    }
    let mut support_names = reserve(context.resource_inputs.support_types.len(), owner)?;
    for (index, _) in context.resource_inputs.support_types.iter().enumerate() {
        support_names.push(owner.with_wire(
            request,
            |k| names::indexed("LSupport_S", index, k),
            rejected,
        )?);
    }
    let mut type_names = reserve(
        native
            .len()
            .checked_add(support_names.len())
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?,
        owner,
    )?;
    for (ty, reference) in native.iter().zip(&references) {
        owner.unit()?;
        type_names.push(TypeName {
            reference,
            local: ty.name,
        });
    }
    let namespaces = NativeNamespaces {
        runtime: "LwyRuntime",
        values: "LwyValues",
        standard: "LwyStandard",
    };
    for (definition, name) in context
        .resource_inputs
        .support_types
        .iter()
        .zip(&support_names)
    {
        owner.unit()?;
        type_names.push(TypeName {
            reference: &definition.reference,
            local: name,
        });
    }
    let mut support = Tokens::new();
    for definition in &context.resource_inputs.support_types {
        owner.unit()?;
        super::support::declaration(
            &mut support,
            definition,
            &type_names,
            &context.resource_inputs.support_types,
            &namespaces,
            owner,
        )?;
    }
    let families = FamilyInput {
        types: &native,
        namespaces,
        representations_name: "LwyRepresentations",
    };
    let imports = FactoryImports {
        runtime: imports::package(context.structural, "@learnwy/app-core/runtime", owner)?,
        values: imports::package(context.structural, "@learnwy/app-core/values", owner)?,
        standard: imports::package(context.structural, "@learnwy/app-core/std", owner)?,
        runtime_namespace: "LwyRuntime",
        values_namespace: "LwyValues",
        standard_namespace: "LwyStandard",
        names: RuntimeNames {
            context: "LwyContext",
            call: "LwyCall",
            cleanup: "LwyCleanup",
            action: "LwyAction",
        },
    };
    let Some(first) = body.factories.first() else {
        return owner.reject(rejected(E::MissingReference));
    };
    canonical::emit(
        &families,
        [imports.runtime, imports.values, imports.standard],
        &support.finish(),
        first.origin,
        draft,
        owner,
    )?;
    let mut output = reserve(body.factories.len(), owner)?;
    for (index, factory) in body.factories.iter().enumerate() {
        owner.unit()?;
        let path = placements::factory_path(factory.export, context.structural, owner)?;
        let mut omit_imports = false;
        for previous in &output {
            owner.unit()?;
            let previous: &FactoryEmission<'f> = previous;
            omit_imports |= owner
                .compare_bytes(previous.actual.file.path.as_bytes(), path.as_bytes())?
                .is_eq();
        }
        let entries = factory_entries::emit(
            factory.export,
            body,
            context.facts,
            selected.plan,
            &draft.types().api.operations,
            &native,
            owner,
        )?;
        let (profile_name, entries_name) = owner.with_wire(
            request,
            |k| {
                Ok((
                    names::indexed("LwyFactoryProfile", index, k)?,
                    names::indexed("LwyFactoryEntries", index, k)?,
                ))
            },
            rejected,
        )?;
        let actual = super::super::factory_source::emit(
            &FactoryInput {
                export: factory.export,
                path: &path,
                profile_name: &profile_name,
                entries_name: &entries_name,
                entries: &entries,
                types: &type_names,
                imports: &imports,
                families: &families,
                type_source: &[],
                prepared_types: Some(selected.types),
                omit_imports,
                shared_types: Some(SharedFactoryTypes {
                    module: canonical::IMPORT,
                    owners: canonical::OWNERS,
                }),
                origin: factory.origin,
                registration_contract: body.profile.contract,
            },
            owner,
        )?;
        output.push(FactoryEmission {
            actual,
            selected_export: factory.export,
        });
    }
    super::factory_modules::collect(&mut output, draft, owner)?;
    Ok(output)
}
