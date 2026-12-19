//! Closed minor-3 source references remain separate from executable direct imports.
use super::*;

fn operation_role(role: CodecRuntimeRoleV1) -> crate::semantic::target_types::ValueOperationRoleV1 {
    use crate::semantic::target_types::ValueOperationRoleV1 as V;
    match role {
        CodecRuntimeRoleV1::Value => V::CodecValue,
        CodecRuntimeRoleV1::Encode => V::CodecEncode,
        CodecRuntimeRoleV1::Decode => V::CodecDecode,
        CodecRuntimeRoleV1::ToJson => V::CodecToJson,
        CodecRuntimeRoleV1::FromJson => V::CodecFromJson,
        CodecRuntimeRoleV1::Schema => V::CodecSchema,
        CodecRuntimeRoleV1::Version => V::CodecIdentity,
    }
}

pub(super) fn references(
    resource: &TargetTypeResourceV1,
    codec: &CodecRuntimeResourceV1,
    artifacts: &super::super::super::graph::provenance::artifact_source::ArtifactSource<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for (index, import) in codec.imports.iter().enumerate() {
        k.unit()?;
        let mut selected_export = false;
        for selected in &codec.abi.exports {
            k.unit()?;
            selected_export |= selected.signature == import.export;
        }
        if !selected_export {
            return Err(E::MissingReference);
        }
        let artifact = k
            .find(&resource.artifacts, &import.artifact, |entry| &entry.path)?
            .ok_or(E::Integrity)?;
        if artifact.kind != crate::semantic::symbol::ArtifactKind::TargetSource
            || import.span.start >= import.span.end
            || import.span.end > artifact.bytes
        {
            return Err(E::SymbolMismatch);
        }
        span(
            artifacts,
            &import.artifact,
            &import.span,
            &[b"import * as LwyRuntime from \"@learnwy/app-core/runtime\";\n"],
            k,
        )?;
        for previous in &codec.imports[..index] {
            k.unit()?;
            if previous.export == import.export && k.equal(&previous.artifact, &import.artifact)? {
                return Err(E::DuplicateKey);
            }
        }
    }
    k.canonical(&codec.static_helpers, |key| key)?;
    for key in &codec.static_helpers {
        k.unit()?;
        if resource.request.codecs.is_empty()
            || !k
                .compare_bytes(key.contract_id.as_bytes(), b"H-WIRE")?
                .is_eq()
            || !k.compare_bytes(key.symbol.as_bytes(), b"C/derive")?.is_eq()
        {
            return Err(E::HelperMismatch);
        }
        let requirement = k
            .find(&resource.helper_requirements, &key.contract_id, |item| {
                &item.contract_id
            })?
            .ok_or(E::MissingReference)?;
        if !k.equal(&key.revision, &requirement.revision)?
            || !k.contains(&requirement.symbols, &key.symbol)?
        {
            return Err(E::HelperMismatch);
        }
    }
    for (index, reference) in codec.symbols.iter().enumerate() {
        k.unit()?;
        if resource
            .symbol_bindings
            .get(reference.symbol as usize)
            .is_none()
            || codec.abi.bindings.get(reference.binding as usize).is_none()
        {
            return Err(E::MissingReference);
        }
        if let Some(previous) = index.checked_sub(1).and_then(|at| codec.symbols.get(at)) {
            if (previous.symbol, previous.binding) >= (reference.symbol, reference.binding) {
                return Err(E::DuplicateKey);
            }
        }
        let symbol = resource
            .symbol_bindings
            .get(reference.symbol as usize)
            .ok_or(E::MissingReference)?;
        let binding = codec
            .abi
            .bindings
            .get(reference.binding as usize)
            .ok_or(E::MissingReference)?;
        if let CodecImplementationRecipeV1::SelectedEntry { role, identity, .. } = &binding.recipe {
            let mut linked = 0u32;
            for link in &resource.operation_links {
                k.unit()?;
                if link.symbol != reference.symbol {
                    continue;
                }
                let operation = resource
                    .api
                    .operations
                    .get(link.operation as usize)
                    .ok_or(E::MissingReference)?;
                let Some(actual_identity) = &link.codec_identity else {
                    continue;
                };
                if operation.type_id == binding.value
                    && operation.role == operation_role(*role)
                    && k.equal(actual_identity, identity)?
                    && k.equal(&operation.signature, &binding.signature)?
                {
                    linked = linked.checked_add(1).ok_or(E::Limit)?;
                }
            }
            if linked != 1 {
                return Err(E::ProjectionMismatch);
            }
        }
        if reference.calls.len() != binding.exports.len() {
            return Err(E::HelperMismatch);
        }
        for (call, expected) in reference.calls.iter().zip(&binding.exports) {
            k.unit()?;
            if call.export != *expected || !k.equal(&call.artifact, &symbol.target.artifact)? {
                return Err(E::SymbolMismatch);
            }
            let artifact = k
                .find(&resource.artifacts, &call.artifact, |entry| &entry.path)?
                .ok_or(E::Integrity)?;
            if artifact.kind != crate::semantic::symbol::ArtifactKind::TargetSource
                || call.span.start >= call.span.end
                || call.span.end > artifact.bytes
            {
                return Err(E::SymbolMismatch);
            }
            span(
                artifacts,
                &call.artifact,
                &call.span,
                &[b"LwyRuntime.", call.export.export_name().as_bytes(), b"("],
                k,
            )?;
            let mut found = 0u32;
            for import in &codec.imports {
                k.unit()?;
                if import.export == call.export && k.equal(&import.artifact, &call.artifact)? {
                    found = found.checked_add(1).ok_or(E::Limit)?;
                }
            }
            if found != 1 {
                return Err(E::MissingReference);
            }
        }
    }
    for (index, binding) in codec.abi.bindings.iter().enumerate() {
        k.unit()?;
        if !matches!(
            &binding.recipe,
            CodecImplementationRecipeV1::SelectedEntry { .. }
        ) {
            continue;
        }
        let index = u32::try_from(index).map_err(|_| E::Limit)?;
        let mut count = 0u32;
        for reference in &codec.symbols {
            k.unit()?;
            if reference.binding == index {
                count = count.checked_add(1).ok_or(E::Limit)?;
            }
        }
        if count != 1 {
            return Err(E::MissingReference);
        }
    }
    Ok(())
}

fn span(
    artifacts: &super::super::super::graph::provenance::artifact_source::ArtifactSource<'_>,
    path: &str,
    span: &crate::semantic::request::ByteRange,
    expected: &[&[u8]],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let bytes = artifacts.get(path, k)?.ok_or(E::Integrity)?;
    let start = usize::try_from(span.start).map_err(|_| E::Limit)?;
    let end = usize::try_from(span.end).map_err(|_| E::Limit)?;
    let selected = bytes.get(start..end).ok_or(E::Integrity)?;
    let mut at = 0usize;
    for part in expected {
        k.unit()?;
        let end = at.checked_add(part.len()).ok_or(E::Limit)?;
        let actual = selected.get(at..end).ok_or(E::SymbolMismatch)?;
        if !k.compare_bytes(actual, part)?.is_eq() {
            return Err(E::SymbolMismatch);
        }
        at = end;
    }
    if at != selected.len() {
        return Err(E::SymbolMismatch);
    }
    Ok(())
}

/// A frozen source helper is satisfied by an actual Codec symbol link or static derive.
pub(super) fn supplies(
    resource: &TargetTypeResourceV1,
    codec: &CodecRuntimeResourceV1,
    requirement: &HelperRequirement,
    symbol: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    for key in &codec.static_helpers {
        k.unit()?;
        if k.equal(&key.contract_id, &requirement.contract_id)?
            && k.equal(&key.revision, &requirement.revision)?
            && k.compare_bytes(key.symbol.as_bytes(), symbol.as_bytes())?
                .is_eq()
        {
            return Ok(true);
        }
    }
    for reference in &codec.symbols {
        k.unit()?;
        let binding = codec
            .abi
            .bindings
            .get(reference.binding as usize)
            .ok_or(E::MissingReference)?;
        let CodecSourceOperationV1::Helper { key, .. } = &binding.source else {
            continue;
        };
        if resource
            .symbol_bindings
            .get(reference.symbol as usize)
            .is_none()
        {
            return Err(E::MissingReference);
        }
        if k.equal(&key.contract_id, &requirement.contract_id)?
            && k.equal(&key.revision, &requirement.revision)?
            && k.compare_bytes(key.symbol.as_bytes(), symbol.as_bytes())?
                .is_eq()
        {
            return Ok(true);
        }
    }
    Ok(false)
}
