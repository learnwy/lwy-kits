use crate::semantic::render::rust::text;
use crate::semantic::{
    graph::TypeId,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn ty(id: TypeId, k: &mut Kernel<'_, '_>) -> Result<String, E> {
    text::string(k, |o, k| {
        o.push("T", k)?;
        o.unsigned(u64::from(id.0), k)
    })
}
pub(super) fn local(id: TypeId, k: &mut Kernel<'_, '_>) -> Result<String, E> {
    text::string(k, |o, k| {
        o.push("t", k)?;
        o.unsigned(u64::from(id.0), k)
    })
}
pub(super) fn operation(
    id: TypeId,
    role: &str,
    member: Option<usize>,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    text::string(k, |o, k| {
        o.push("t", k)?;
        o.unsigned(u64::from(id.0), k)?;
        o.push("_", k)?;
        o.push(role, k)?;
        if let Some(i) = member {
            o.push("_", k)?;
            o.unsigned(i as u64, k)?;
        }
        Ok(())
    })
}
pub(super) fn checked(name: &str, limit: u32, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    k.ident(name)?;
    if name.len() > limit as usize {
        return Err(E::SymbolMismatch);
    }
    Ok(())
}
