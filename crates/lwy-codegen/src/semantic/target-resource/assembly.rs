//! Shared controlled completion for actual target-emitter output, never a target stub.
use super::{admit, kernel::Kernel, *};
use crate::semantic::{render_control::*, request::*, symbol::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
/// Complete an actual target's in-memory output under the accepted shared source kernels.
///
/// Target renderers supply real declarations and bytes. This validates current public
/// metadata, encodes/admit-checks the complete resource, and publishes one private
/// output owner. It does not compile target code, create checked source authority or
/// replace the caller's live guard, behavior emission and publication checks.
pub fn assemble_source_target_types_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    range: Option<&SourceValidatedRangeRequestV1<'_>>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, &options.control, range)?;
    assemble_source_target_types_with_work_v1(
        request, types, projection, options, validation, &mut owner,
    )
}
/// Complete actual target output without resetting planning, emission or Range work.
/// The fixed Range admission was already charged once when this owner was created.
pub fn assemble_source_target_types_with_work_v1(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &SourceTargetRenderOptionsV1<'_>,
    validation: &RenderValidationContext,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<SourceTargetTypesV1, SourceTypeRenderErrorV1> {
    owner.check(request, Some(&options.control))?;
    let range = owner.range;
    let work = &mut owner.work;
    let result = {
        let mut k = Kernel {
            work: &mut *work,
            bytes: request.limits.artifact_bytes,
        };
        let assembly = TargetTypeAssemblyOptionsV1 {
            internal_hasher: options.internal_hasher,
            structural: options.structural,
            binding: options.binding,
            resource_inputs: options.resource_inputs,
        };
        prepare(
            request,
            types,
            projection,
            &assembly,
            validation,
            AssemblyRange {
                inputs: range.map(|range| range.structural.inputs()),
                source_binding: range.map(|range| range.binding()),
            },
            &mut k,
        )
        .and_then(super::legacy_assembly::publish)
    };
    match result {
        Ok(owner) => Ok(owner),
        Err(error) => work.reject(super::source::mapped(error)),
    }
}
pub(super) struct AssemblyRange<'a> {
    pub(super) inputs: Option<RangeRenderInputsV1<'a>>,
    pub(super) source_binding: Option<&'a TargetRequestBindingV1>,
}
pub(super) fn prepare(
    request: &TypeEmissionRequest,
    types: &TargetTypesV1,
    projection: &TargetResourceProjectionV1,
    options: &TargetTypeAssemblyOptionsV1<'_>,
    validation: &RenderValidationContext,
    attachment: AssemblyRange<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<RetainedAssembly, E> {
    let AssemblyRange {
        inputs: range,
        source_binding,
    } = attachment;
    if !k.equal(options.binding, &projection.binding)?
        || !k.equal(&options.binding.semantics, &request.graph.semantics)?
        || !k.equal(&validation.semantics, &request.graph.semantics)?
        || !k.equal(
            &options.structural.package.profile.revision,
            &options.binding.profile,
        )?
    {
        return Err(E::RequestMismatch);
    }
    if options.structural.package.package.identity.is_empty()
        || options.structural.package.package.version.is_empty()
        || options.structural.package.package.public_entry.is_empty()
    {
        return Err(E::ProjectionMismatch);
    }
    for root in &options.structural.package.module_roots {
        k.path(&root.path)?;
    }
    if !projection.range_bindings.is_empty() {
        let range = range.ok_or(E::RangeMismatch)?;
        if let Some(binding) = source_binding {
            if !k.equal(binding, options.binding)? {
                return Err(E::RangeMismatch);
            }
        }
        if range.bindings.len() != projection.range_bindings.len() {
            return Err(E::RangeMismatch);
        }
        for (admitted, projected) in range.bindings.iter().zip(&projection.range_bindings) {
            if !k.equal(admitted, projected)? {
                return Err(E::RangeMismatch);
            }
        }
    } else if range.is_some() {
        return Err(E::RangeMismatch);
    }
    for node in &request.graph.nodes {
        if let crate::semantic::graph::TypeShape::LibraryOpaque {
            identity,
            role,
            arguments,
            representation_contract,
        } = &node.shape
        {
            let trusted = k
                .find(
                    &validation.opaque_declarations,
                    &identity.declaration,
                    |declaration| &declaration.declaration,
                )?
                .ok_or(E::RequestMismatch)?;
            if trusted.role != *role
                || trusted.type_arity != identity.type_arguments.len()
                || trusted.const_arity != identity.const_arguments.len()
                || !k.equal(arguments, &identity.type_arguments)?
                || !k.equal(representation_contract, &trusted.representation_contract)?
            {
                return Err(E::RequestMismatch);
            }
            let selected = k
                .find(
                    &options.structural.opaque,
                    &identity.declaration,
                    |opaque| &opaque.declaration,
                )?
                .ok_or(E::RequestMismatch)?;
            if selected.role != *role
                || selected.type_arity as usize != identity.type_arguments.len()
                || !k.equal(&selected.representation, representation_contract)?
            {
                return Err(E::RequestMismatch);
            }
        }
    }
    if projection.declarations.len() != options.resource_inputs.declarations.len() {
        return Err(E::MissingReference);
    }
    for admitted in &options.resource_inputs.declarations {
        let projected = k
            .find(&projection.declarations, &admitted.symbol, |declaration| {
                &declaration.symbol
            })?
            .ok_or(E::MissingReference)?;
        if !k.equal(admitted, projected)? {
            return Err(E::ProjectionMismatch);
        }
    }
    let admitted = super::internal_hasher::admit(
        request,
        &projection.declarations,
        options.binding,
        Some(&options.structural.package.profile),
        options.internal_hasher,
        Some(options.structural),
        k,
    )?;
    super::internal_hasher::bodies(&projection.definitions, &admitted, k)?;
    let mut map = super::key_index::KeyIndex::new(projection.definitions.len())?;
    let mut supports = 0usize;
    for definition in &projection.definitions {
        k.unit()?;
        let key = match &definition.body {
            DefinitionBodyV1::RequestNode { type_id } => {
                k.key(&TargetTypeRefV1::Graph(*type_id))?
            }
            DefinitionBodyV1::InternalHasherBorrow { reference, .. } => k.key(reference)?,
            DefinitionBodyV1::LibraryInstance { reference, .. } => {
                supports += 1;
                k.key(reference)?
            }
        };
        map.insert(key, definition.id, k.work)?;
    }
    if supports != options.resource_inputs.support_types.len() {
        return Err(E::MissingReference);
    }
    for support in &options.resource_inputs.support_types {
        k.unit()?;
        let key = k.key(&support.reference)?;
        let id = *map.get(&key, k.work)?.ok_or(E::MissingReference)?;
        let definition = projection
            .definitions
            .get(id.0 as usize)
            .ok_or(E::MissingReference)?;
        let DefinitionBodyV1::LibraryInstance {
            origin,
            derives,
            shape,
            ..
        } = &definition.body
        else {
            return Err(E::ProjectionMismatch);
        };
        let expected = super::shape_map::shape(&support.shape, &map, k)?;
        if support.origin != *origin
            || !k.equal(&support.derives, derives)?
            || !k.equal(&expected, shape)?
        {
            return Err(E::ProjectionMismatch);
        }
    }
    if options.structural.package.symbol_limit == 0 {
        return Err(E::ProjectionMismatch);
    }
    for symbol in &projection.symbol_bindings {
        k.unit()?;
        if symbol.target.name.len() as u64 > u64::from(options.structural.package.symbol_limit) {
            return Err(E::SymbolMismatch);
        }
    }
    if options.structural.layouts.len() != projection.layouts.len() {
        return Err(E::ProjectionMismatch);
    }
    for layout in &options.structural.layouts {
        let projected = k
            .find(&projection.layouts, &layout.symbol, |layout| &layout.symbol)?
            .ok_or(E::MissingReference)?;
        if !k.equal(layout, projected)? {
            return Err(E::ProjectionMismatch);
        }
    }
    let mut count = options.structural.bindings.len();
    for opaque in &options.structural.opaque {
        k.unit()?;
        count = count.checked_add(opaque.operations.len()).ok_or(E::Limit)?;
    }
    k.work.admit_items(count as u64).map_err(|_| E::Limit)?;
    let mut bindings = Vec::new();
    bindings.try_reserve_exact(count).map_err(|_| E::Limit)?;
    for binding in &options.structural.bindings {
        k.unit()?;
        bindings.push(binding);
    }
    for opaque in &options.structural.opaque {
        for binding in &opaque.operations {
            k.unit()?;
            bindings.push(binding);
        }
    }
    for import in &projection.helper_imports {
        let mut selected = None;
        for binding in &bindings {
            k.unit()?;
            if k.equal(&binding.requirement.contract_id, &import.key.contract_id)?
                && k.equal(&binding.requirement.revision, &import.key.revision)?
                && k.equal(&binding.symbol_id, &import.key.symbol)?
            {
                if selected.is_some() {
                    return Err(E::HelperMismatch);
                }
                selected = Some(*binding);
            }
        }
        let binding = selected.ok_or(E::HelperMismatch)?;
        if !k.equal(&binding.declaration, &import.declaration)?
            || !k.equal(&binding.target.module, &import.module)?
            || !k.equal(&binding.target.name, &import.name)?
            || !k.equal(&binding.target.package.public_entry, &import.public_entry)?
            || binding.convention != import.convention
            || !k.contains(&binding.requirement.symbols, &binding.symbol_id)?
        {
            return Err(E::HelperMismatch);
        }
        if !k.equal(&binding.target.package, &options.structural.package.package)?
            && !k.contains(
                &options.structural.package.dependencies,
                &binding.target.package,
            )?
        {
            return Err(E::HelperMismatch);
        }
        match (&binding.abi, &import.abi) {
            (BoundaryAbi::Native { contract }, Some(actual)) if k.equal(contract, actual)? => {}
            (BoundaryAbi::LanguageModule { .. }, None) => {}
            _ => return Err(E::HelperMismatch),
        }
    }
    // Consume the owner validated against these same immutable artifact inputs.
    // Its canonical data produced the exact returned bytes; no fresh meter,
    // external callback or second decode/validation pass is needed.
    let (artifact, resource) = admit::encode_validated_with_internal_hasher_work(
        request,
        types,
        projection,
        options.internal_hasher,
        k.work,
    )?
    .into_parts();
    let mut files = Vec::new();
    files
        .try_reserve_exact(types.rendered.files.len().checked_add(1).ok_or(E::Limit)?)
        .map_err(|_| E::Limit)?;
    for file in &types.rendered.files {
        k.unit()?;
        let mut bytes =
            RenderBufferV1::new(file.bytes.len() as u64, k.bytes, k.work).map_err(|_| E::Limit)?;
        bytes
            .append(&file.bytes, k.bytes, k.work)
            .map_err(|_| E::Limit)?;
        let bytes = bytes.finish(k.work).map_err(|_| E::Limit)?;
        files.push(ArtifactFile {
            path: k.copy(&file.path)?,
            kind: file.kind,
            bytes,
            content: k.copy(&file.content)?,
            media_type: k.copy(&file.media_type)?,
            origin_ids: k.copy(&file.origin_ids)?,
        });
    }
    files.push(artifact);
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(RetainedAssembly { files, resource })
}
pub(super) struct RetainedAssembly {
    pub(super) files: Vec<ArtifactFile>,
    pub(super) resource: ResolvedTargetTypeResourceV1,
}
