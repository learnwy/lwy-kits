//! Identity values and provenance DAG checks without ambient source lookup.
use super::super::super::{kernel::Kernel, wire::codec::wire_write, *};
use super::provenance_table::{OriginIndex, indexed_table, table};
use crate::semantic::{graph::*, request::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeSet;
fn ascii(value: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if value.is_empty() {
        return Err(E::GraphInvalid);
    }
    for byte in value.bytes() {
        k.unit()?;
        if !byte.is_ascii_alphanumeric() && !b"._-/:@".contains(&byte) {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
pub(in crate::semantic::target_resource) fn validate<'a>(
    resource: &'a TargetTypeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<OriginIndex<'a>, E> {
    validate_inner(resource, None, k)
}
pub(in crate::semantic::target_resource) fn validate_codec<'a>(
    resource: &'a TargetTypeResourceV1,
    codec: &CodecRuntimeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<OriginIndex<'a>, E> {
    if !k.equal(&resource.binding.profile, &codec.abi.profile.revision)? {
        return Err(E::RequestMismatch);
    }
    validate_inner(resource, Some(codec), k)
}
fn validate_inner<'a>(
    resource: &'a TargetTypeResourceV1,
    codec: Option<&CodecRuntimeResourceV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<OriginIndex<'a>, E> {
    if resource.request.graph.schema != "lwy.semantic-types"
        || resource.request.graph.major != 1
        || resource.request.graph.minor != 0
    {
        return Err(E::RequestMismatch);
    }
    request_metadata(&resource.request, true, k)?;
    if resource.binding.request.authority.is_empty()
        || resource.binding.request.instance.len() != 32
    {
        return Err(E::RequestMismatch);
    }
    ascii(&resource.binding.request.authority, k).map_err(|error| {
        if error == E::Limit {
            error
        } else {
            E::RequestMismatch
        }
    })?;
    for byte in resource.binding.request.instance.bytes() {
        k.unit()?;
        if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return Err(E::RequestMismatch);
        }
    }
    if !k.equal(
        &resource.request.graph.semantics,
        &resource.binding.semantics,
    )? {
        return Err(E::RequestMismatch);
    }
    k.canonical(&resource.binding.inputs, |input| input)?;
    let mut receipt_count = 0u32;
    let mut previous: Option<&TargetInputRevisionV1> = None;
    for input in &resource.binding.inputs {
        k.unit()?;
        if input.kind == TargetInputKindV1::CodecRuntimeReceipt {
            let selected = codec.ok_or(E::RequestMismatch)?;
            if !k
                .compare_bytes(
                    input.key.as_bytes(),
                    b"typescript-codec-runtime-abi-receipt",
                )?
                .is_eq()
                || !k.equal(&input.revision, &selected.abi.receipt)?
            {
                return Err(E::RequestMismatch);
            }
            receipt_count = receipt_count.checked_add(1).ok_or(E::Limit)?;
        }
        if input.key.is_empty() {
            return Err(E::RequestMismatch);
        }
        if let Some(old) = previous {
            super::super::super::assembly::admission::binding::distinct_input_key(old, input, k)?;
        }
        previous = Some(input);
    }
    if codec.is_some() && receipt_count != 1 {
        return Err(E::RequestMismatch);
    }
    let origins = indexed_table(&resource.origins, k)?;
    for entry in &resource.request.origins.entries {
        k.unit()?;
        let generated = origins.get(&entry.id).ok_or(E::MissingReference)?;
        if !k.equal(entry, *generated)? {
            return Err(E::ProjectionMismatch);
        }
    }
    for declaration in &resource.declarations {
        k.unit()?;
        if !origins.contains_key(&declaration.origin) {
            return Err(E::MissingReference);
        }
    }
    if !k.equal(
        &resource.request.origins.snapshot,
        &resource.origins.snapshot,
    )? {
        return Err(E::ProjectionMismatch);
    }
    // The full resource walk includes the same immutable request.
    values(resource, k)?;
    Ok(origins)
}
pub(in crate::semantic::target_resource) fn values(
    value: &dyn super::super::super::wire::Wire,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = k.bytes;
    wire_write::visit(value, bytes, k.work, &mut |value, work| {
        let mut k = Kernel { work, bytes };
        if let Some(revision) = value.as_any().downcast_ref::<Revision>() {
            ascii(&revision.component, &mut k)?;
            if revision.major == 0 {
                return Err(E::GraphInvalid);
            }
        }
        if let Some(package) = value.as_any().downcast_ref::<PackageInstanceId>() {
            ascii(&package.name, &mut k)?;
            for (part, prerelease) in [
                (&package.version.prerelease, true),
                (&package.version.build, false),
            ] {
                if let Some(part) = part {
                    for segment in part.split('.') {
                        if segment.is_empty() {
                            return Err(E::GraphInvalid);
                        }
                        let mut numeric = true;
                        for byte in segment.bytes() {
                            k.unit()?;
                            numeric &= byte.is_ascii_digit();
                            if !byte.is_ascii_alphanumeric() && byte != b'-' {
                                return Err(E::GraphInvalid);
                            }
                        }
                        if prerelease && numeric && segment.len() > 1 && segment.starts_with('0') {
                            return Err(E::GraphInvalid);
                        }
                    }
                }
            }
        }
        if let Some(module) = value.as_any().downcast_ref::<ModuleId>() {
            if module.path.is_empty() {
                return Err(E::GraphInvalid);
            }
            for part in &module.path {
                k.ident(part)?;
            }
        }
        if let Some(symbol) = value.as_any().downcast_ref::<RenderSymbolId>() {
            if symbol.declaration_path.is_empty() {
                return Err(E::GraphInvalid);
            }
            for part in &symbol.declaration_path {
                k.ident(part)?;
            }
            if matches!(
                symbol.kind,
                DeclarationKind::Local | DeclarationKind::Parameter | DeclarationKind::Method
            ) != symbol.occurrence.is_some()
            {
                return Err(E::GraphInvalid);
            }
        }
        if let Some(operation) = value.as_any().downcast_ref::<OperationRef>() {
            ascii(&operation.interface_id, &mut k)?;
            k.ident(&operation.operation)?;
            if operation.version == 0 {
                return Err(E::GraphInvalid);
            }
        }
        Ok(())
    })
}
pub(in crate::semantic::target_resource) fn request(
    request: &TypeEmissionRequest,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if request.graph.schema != "lwy.semantic-types"
        || request.graph.major != 1
        || request.graph.minor != 0
    {
        return Err(E::GraphInvalid);
    }
    request_metadata(request, false, k)?;
    values(request, k)
}
fn request_metadata(
    request: &TypeEmissionRequest,
    canonical: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    table(&request.origins, k)?;
    super::super::super::codec::helper_metadata::validate(&request.helper_contracts, k)?;
    let modules = if canonical {
        k.canonical_keys(&request.module_names, |mapping| &mapping.module)?
    } else {
        k.ordered_keys(&request.module_names, |mapping| &mapping.module)?
    };
    k.order(&request.module_names, |mapping| &mapping.target)?;
    for mapping in &request.module_names {
        k.unit()?;
        if mapping.target.is_empty() {
            return Err(E::GraphInvalid);
        }
        for token in &mapping.target {
            k.ident(token)?;
        }
    }
    for node in &request.graph.nodes {
        if let Some(identity) = node.shape.identity() {
            let key = k.key(&identity.declaration.module)?;
            if modules.find(&key, k)?.is_none() {
                return Err(E::GraphInvalid);
            }
        }
    }
    for alias in &request.graph.aliases {
        let key = k.key(&alias.symbol.module)?;
        if modules.find(&key, k)?.is_none() {
            return Err(E::GraphInvalid);
        }
    }
    if let Dialect::Kotlin { route, jvm_target } = &request.dialect {
        if match route {
            KotlinRoute::Native => jvm_target.is_some(),
            _ => !jvm_target.is_some_and(|version| version >= 8),
        } {
            return Err(E::GraphInvalid);
        }
    }
    k.order(&request.native_exports, |export| &export.name)?;
    for export in &request.native_exports {
        k.unit()?;
        k.ident(&export.name)?;
        let key = k.key(&export.function.module)?;
        if export.function.kind != DeclarationKind::Function || modules.find(&key, k)?.is_none() {
            return Err(E::GraphInvalid);
        }
        if !matches!(
            k.find(&request.graph.nodes, &export.callable, |node| &node.id)?
                .map(|node| &node.shape),
            Some(TypeShape::Callable(_))
        ) {
            return Err(E::GraphInvalid);
        }
        for argument in &export.type_arguments {
            if k.find(&request.graph.nodes, argument, |node| &node.id)?
                .is_none()
            {
                return Err(E::MissingReference);
            }
        }
        if export.abi.major == 0
            || export.abi.byte_bits != 8
            || !matches!(export.abi.pointer_bits, 16 | 32 | 64)
            || export.abi.layout != AbiLayout::OpaqueV1
        {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}
/// Request-level admission before either opaque Range owner can be published.
pub(in crate::semantic::target_resource) fn range_request_bounds(
    request: &TypeEmissionRequest,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let limits = &request.limits;
    if limits.type_nodes == 0
        || limits.artifact_files == 0
        || limits.artifact_bytes == 0
        || limits.steps == 0
        || request.graph.nodes.len() as u64 > limits.type_nodes
    {
        return Err(E::Limit);
    }
    let mut nodes = BTreeSet::new();
    let mut origins = BTreeSet::new();
    let mut roots = BTreeSet::new();
    for node in &request.graph.nodes {
        k.unit()?;
        if !nodes.insert(node.id) {
            return Err(E::GraphInvalid);
        }
    }
    for origin in &request.origins.entries {
        k.unit()?;
        origins.insert(origin.id);
    }
    for root in &request.graph.roots {
        k.unit()?;
        if !nodes.contains(root) || !roots.insert(*root) {
            return Err(E::GraphInvalid);
        }
    }
    k.order(&request.graph.aliases, |alias| &alias.symbol)
        .map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::GraphInvalid
            }
        })?;
    for alias in &request.graph.aliases {
        k.unit()?;
        if alias.symbol.kind != DeclarationKind::Alias
            || !nodes.contains(&alias.target)
            || !origins.contains(&alias.origin)
        {
            return Err(E::GraphInvalid);
        }
        for node in &request.graph.nodes {
            k.unit()?;
            if let Some(identity) = node.shape.identity() {
                if k.equal(&alias.symbol, &identity.declaration)? {
                    return Err(E::GraphInvalid);
                }
            }
        }
    }
    Ok(())
}
