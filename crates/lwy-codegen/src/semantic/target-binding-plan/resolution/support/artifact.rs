//! Common artifact media and origin indexing for canonical binding files.
use super::super::super::TargetBindingReadErrorV1 as E;
use crate::semantic::{
    graph::OriginId,
    target_resource::{TargetResourceReadErrorV1 as R, wire::closed_wire::Kernel},
};

pub(in crate::semantic::target_binding_plan) const MEDIA: &str =
    "application/vnd.lwy.target-binding-plan+json";

pub(in crate::semantic::target_binding_plan) fn insert_origin(
    values: &mut Vec<OriginId>,
    origin: OriginId,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for value in values.iter() {
        k.unit()?;
        if *value == origin {
            return Ok(());
        }
    }
    k.unit()?;
    if values.len() == values.capacity() {
        for _ in values.iter() {
            k.unit()?;
        }
    }
    values.try_reserve(1).map_err(|_| R::Limit)?;
    values.push(origin);
    let mut at = values.len() - 1;
    while at > 0 {
        k.unit()?;
        if values[at - 1] < values[at] {
            break;
        }
        values.swap(at - 1, at);
        at -= 1;
    }
    Ok(())
}
