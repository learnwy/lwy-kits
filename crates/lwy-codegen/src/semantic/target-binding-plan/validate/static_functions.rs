//! Static identity admission borrows the independent source-resource header.
use super::*;
use crate::semantic::target_binding_plan::semantic_inputs::Metadata;
use crate::semantic::target_resource::{DeclarationBindingV1, DeclarationBodyV1};

pub(super) fn validate(
    row: &LeafDispositionV1,
    raw: &BindingBuiltinInputV1<'_>,
    resource: &Metadata<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    validate_with_lookup(row, raw, resource, k, |symbol, k| {
        k.find(resource.declarations, symbol, |r| &r.symbol)
    })
}

pub(super) fn validate_with_lookup<'a>(
    row: &LeafDispositionV1,
    raw: &BindingBuiltinInputV1<'_>,
    resource: &Metadata<'a>,
    k: &mut Kernel<'_, '_>,
    find: impl FnOnce(
        &RenderSymbolId,
        &mut Kernel<'_, '_>,
    ) -> Result<Option<&'a DeclarationBindingV1>, R>,
) -> Result<(), E> {
    let BuiltinSourceRef::Symbol(symbol) = raw.source else {
        return Err(E::IndexMismatch);
    };
    if raw.category != BindingBuiltinCategoryV1::Function
        || !raw.static_only
        || raw.signature.is_none()
        || !matches!(
            symbol.kind,
            DeclarationKind::Function | DeclarationKind::Method
        )
        || !k.equal(&row.source, raw.source)?
    {
        return Err(E::IndexMismatch);
    }
    let header = find(symbol, k)?.ok_or(E::IndexMismatch)?;
    // FRONT owns metadata alias/finite normalization. The independent header
    // retains the richer actual signature; raw bytes need not equal that shape.
    if !matches!(&header.body, DeclarationBodyV1::Callable { .. })
        || !k.equal(&header.origin, &row.origin)?
    {
        return Err(E::IndexMismatch);
    }
    let origin = resource
        .origins
        .find(header.origin, k)?
        .ok_or(E::IndexMismatch)?;
    if origin.source.is_none()
        || origin.transform != OriginTransform::Source
        || !origin
            .symbol
            .as_ref()
            .map(|s| k.equal(s, symbol))
            .transpose()?
            .unwrap_or(false)
    {
        return Err(E::IndexMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
