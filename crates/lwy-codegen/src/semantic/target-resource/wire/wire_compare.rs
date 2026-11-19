//! Complete independent validation precedes canonical byte comparison.
use super::super::TargetResourceReadErrorV1 as E;
use super::{codec::wire_write, wire::Wire};
use crate::semantic::render_control::RenderWorkV1;
pub(in crate::semantic::target_resource) fn equal(
    a: &dyn Wire,
    b: &dyn Wire,
    limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<bool, E> {
    // Keep left-before-right validation/error priority. Even an early mismatch
    // cannot hide an invalid late field or the other value's byte/control bound.
    let left = wire_write::sequence(a, limit, work)?;
    let right = wire_write::sequence(b, limit, work)?;
    let mut left = left.iter();
    let mut right = right.iter();
    loop {
        work.unit().map_err(|_| E::Limit)?;
        if left.skip_same_field(&mut right) {
            continue;
        }
        match (left.next(), right.next()) {
            (Some(a), Some(b)) if a == b => {}
            (None, None) => return Ok(true),
            _ => return Ok(false),
        }
    }
}
