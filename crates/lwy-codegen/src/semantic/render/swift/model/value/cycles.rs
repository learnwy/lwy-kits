//! Nominal markers end generic expansion; a structural-only alias cycle cannot.
use super::*;
pub(in crate::semantic::render::swift) fn acyclic(
    model: &Model<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    k.admit_items(model.len() as u64)?;
    let mut states = Vec::new();
    states
        .try_reserve_exact(model.len())
        .map_err(|_| E::Limit)?;
    for _ in 0..model.len() {
        k.unit()?;
        states.push(0u8);
    }
    let capacity = model
        .len()
        .checked_mul(3)
        .and_then(|n| n.checked_add(1))
        .ok_or(E::Limit)?;
    k.admit_items(capacity as u64)?;
    let mut pending = Vec::new();
    pending.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
    for id in model.ids() {
        k.unit()?;
        if model.canonical(id) != id || states[model.index(id, k)?] != 0 {
            continue;
        }
        pending.push((id, false));
        while let Some((id, exit)) = pending.pop() {
            k.unit()?;
            let index = model.index(id, k)?;
            if exit {
                states[index] = 2;
                continue;
            }
            if states[index] == 1 {
                return Ok(false);
            }
            if states[index] == 2 {
                continue;
            }
            states[index] = 1;
            pending.push((id, true));
            let shape = model.get(id, k)?.shape;
            if let Shape::Tuple(references) = shape {
                for reference in references.iter() {
                    k.unit()?;
                    if pending.len() == capacity {
                        return Err(E::Limit);
                    }
                    pending.push((model.resolve(reference, k)?, false));
                }
            } else if shape.identity().is_none() {
                for reference in shape.children().into_iter().flatten() {
                    k.unit()?;
                    if pending.len() == capacity {
                        return Err(E::Limit);
                    }
                    pending.push((model.resolve(reference, k)?, false));
                }
            }
        }
    }
    Ok(true)
}
