//! Source-sized lookups debit the original owner at the point of every visit.
use crate::semantic::native_declarations::admission::{mapped, unit};
use crate::semantic::{
    native_declarations::{CNativeDeclarationErrorV1 as E, CSourceSymbolKey},
    target_resource::SourceTargetWorkV1,
};
pub(super) fn find<'a, T>(
    rows: &'a [T],
    owner: &mut SourceTargetWorkV1<'_, '_>,
    mut predicate: impl FnMut(&T, &mut SourceTargetWorkV1<'_, '_>) -> Result<bool, E>,
) -> Result<Option<&'a T>, E> {
    for row in rows {
        unit(owner)?;
        if predicate(row, owner)? {
            return Ok(Some(row));
        }
    }
    Ok(None)
}
pub(super) fn key(
    left: CSourceSymbolKey,
    right: CSourceSymbolKey,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, E> {
    unit(owner)?;
    let category = left.category == right.category;
    unit(owner)?;
    Ok(category && left.id == right.id)
}
pub(super) fn scalar<T: Copy + Eq>(
    left: T,
    right: T,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, E> {
    unit(owner)?;
    Ok(left == right)
}
pub(super) fn text(
    left: &str,
    right: &str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, E> {
    owner
        .compare_bytes(left.as_bytes(), right.as_bytes())
        .map(|o| o.is_eq())
        .map_err(mapped)
}
