//! Metered factory text copies.
use super::*;
pub(in crate::semantic::render::typescript::factory::factory_source) fn copy_text(
    value: &str,
    k: &mut crate::semantic::target_resource::wire::closed_wire::Kernel<'_, '_>,
) -> Result<String, E> {
    if value.len() as u64 > k.byte_limit() {
        return Err(E::Limit);
    }
    k.admit_items(value.len() as u64).map_err(|_| E::Limit)?;
    let mut copy = String::new();
    copy.try_reserve_exact(value.len()).map_err(|_| E::Limit)?;
    for scalar in value.chars() {
        for _ in 0..scalar.len_utf8() {
            k.unit()?;
        }
        copy.push(scalar);
    }
    Ok(copy)
}
