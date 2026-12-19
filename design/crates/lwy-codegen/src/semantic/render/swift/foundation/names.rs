//! Request-local names preserve identity; consumers use the returned symbols.
use super::text;
use crate::semantic::{
    graph::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(in crate::semantic::render::swift) fn type_name(
    id: TypeId,
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let name = text::string(k, |out, k| {
        out.push("LwyType", k)?;
        out.unsigned(u64::from(id.0), k)
    })?;
    checked(name, limit)
}

pub(in crate::semantic::render::swift) fn operation(
    id: TypeId,
    role: &str,
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let name = text::string(k, |out, k| {
        out.push("lwy_t", k)?;
        out.unsigned(u64::from(id.0), k)?;
        out.push("_", k)?;
        out.push(role, k)
    })?;
    checked(name, limit)
}

pub(in crate::semantic::render::swift) fn alias(
    symbol: &RenderSymbolId,
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    // The shared closed encoder owns semantic identity. Full bytes are injective;
    // no hash/truncation or display-name fallback can merge different aliases.
    let identity = k.key(symbol)?;
    let name = text::string(k, |out, k| {
        out.push("LwyAlias_", k)?;
        for byte in &identity {
            k.unit()?;
            let hex = [
                b"0123456789abcdef"[usize::from(byte >> 4)],
                b"0123456789abcdef"[usize::from(byte & 15)],
            ];
            out.push(std::str::from_utf8(&hex).map_err(|_| E::Encoding)?, k)?;
        }
        Ok(())
    })?;
    checked(name, limit)
}

pub(in crate::semantic::render::swift) fn checked(name: String, limit: u32) -> Result<String, E> {
    if name.len() > limit as usize {
        return Err(E::SymbolMismatch);
    }
    Ok(name)
}
