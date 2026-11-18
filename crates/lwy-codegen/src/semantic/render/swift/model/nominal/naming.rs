//! Check the actual emitted public and private names before source publication.
use super::*;
pub(super) fn validate(model: &Model<'_>, limit: u32, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let mut nominal = false;
    for id in model.ids() {
        k.unit()?;
        let n = model.get(id, k)?;
        if let Id::Library(i) = id {
            check(limit, k, |out, k| {
                out.push("LwySupport", k)?;
                out.unsigned(i as u64, k)
            })?;
        }
        if model.canonical(id) != id {
            continue;
        }
        if matches!(n.shape, Shape::Array { .. }) {
            check(limit, k, |out, k| {
                super::super::array::value_name(id, out, k)
            })?;
        }
        if super::sequence::supported(n.shape) {
            nominal = true;
            for prefix in ["t", "openSequence"] {
                check(limit, k, |out, k| token(prefix, id, out, k))?;
            }
            if matches!(n.shape, Shape::Array { .. }) {
                check(limit, k, |out, k| token("finishSequence", id, out, k))?;
            }
        }
        if let Some(fields) = super::product::fields(n.shape) {
            nominal = true;
            for prefix in [
                "LwyProduct",
                "LwyProductValue",
                "t",
                "openProduct",
                "adoptProduct",
                "finishProduct",
            ] {
                check(limit, k, |out, k| token(prefix, id, out, k))?;
            }
            for (index, _) in fields.iter().enumerate() {
                k.unit()?;
                for prefix in ["pField", "productField"] {
                    check(limit, k, |out, k| {
                        members::name(prefix, id, None, index, out, k)
                    })?;
                }
            }
        }
        if n.shape.identity().is_none() {
            continue;
        }
        nominal = true;
        check(limit, k, |out, k| marker(id, out, k))?;
        check(limit, k, |out, k| value::name(id, out, k))?;
        for prefix in ["d", "t", "witness", "adopt", "validate"] {
            check(limit, k, |out, k| token(prefix, id, out, k))?;
        }
        members::fields(&n, |case, index, field| {
            for prefix in ["m", "project", "update"] {
                check(limit, k, |out, k| {
                    members::name(prefix, id, case, index, out, k)
                })?;
            }
            if list_members::element(model, field, k)?.is_some() {
                for prefix in ["a", "element"] {
                    check(limit, k, |out, k| {
                        members::name(prefix, id, case, index, out, k)
                    })?;
                }
            }
            Ok(())
        })?;
        match n.shape {
            Shape::Record { .. } | Shape::Newtype { .. } => check(limit, k, |out, k| {
                members::name("make", id, None, 0, out, k)
            })?,
            _ => members::cases(&n, |case, _, _, _| {
                for prefix in ["c", "matches"] {
                    check(limit, k, |out, k| {
                        members::name(prefix, id, None, case, out, k)
                    })?;
                }
                check(limit, k, |out, k| {
                    members::name("make", id, Some(case), 0, out, k)
                })
            })?,
        }
    }
    if nominal && "LwyNominalBindings".len() > limit as usize {
        return Err(E::SymbolMismatch);
    }
    Ok(())
}
fn check(
    limit: u32,
    k: &mut Kernel<'_, '_>,
    emit: impl FnMut(&mut Text, &mut Kernel<'_, '_>) -> Result<(), E>,
) -> Result<(), E> {
    let name = super::super::text::string(k, emit)?;
    super::super::names::checked(name, limit).map(|_| ())
}
