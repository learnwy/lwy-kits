use crate::semantic::render::cpp::pipeline::driver::wire_error;
use crate::semantic::{
    graph::{Digest, Revision},
    request::{HelperContract, HelperSymbol},
};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1, target_resource::TargetResourceReadErrorV1,
};
use sha2::{Digest as _, Sha256};
pub(in crate::semantic::render::cpp) fn allocation() -> SourceTypeRenderErrorV1 {
    SourceTypeRenderErrorV1::Rejected(wire_error(TargetResourceReadErrorV1::Limit))
}
pub(in crate::semantic::render::cpp) fn text(
    value: &str,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<String, SourceTypeRenderErrorV1> {
    charge(value.len() as u64)?;
    let mut out = String::new();
    out.try_reserve_exact(value.len())
        .map_err(|_| allocation())?;
    out.push_str(value);
    Ok(out)
}
pub(in crate::semantic::render::cpp) fn revision(
    spec: &[u8],
    component: &str,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<Revision, SourceTypeRenderErrorV1> {
    charge(spec.len() as u64 + 64)?;
    let mut hex = String::new();
    hex.try_reserve_exact(64).map_err(|_| allocation())?;
    let digits = b"0123456789abcdef";
    for byte in Sha256::digest(spec) {
        hex.push(digits[usize::from(byte >> 4)] as char);
        hex.push(digits[usize::from(byte & 15)] as char);
    }
    Ok(Revision {
        component: text(component, charge)?,
        major: 1,
        minor: 0,
        patch: 0,
        content: Digest(hex),
    })
}
pub(in crate::semantic::render::cpp) fn contract<C, F>(
    id: &str,
    component: &str,
    spec: &[u8],
    body: Revision,
    catalogue: &[String],
    symbols: F,
    charge: &mut C,
) -> Result<HelperContract, SourceTypeRenderErrorV1>
where
    C: FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
    F: FnOnce(&mut C) -> Result<Vec<HelperSymbol>, SourceTypeRenderErrorV1>,
{
    charge((body.component.len() + body.content.0.len()) as u64)?;
    if body.component != "lwy.app.cpp-body-runtime-abi"
        || (body.major, body.minor, body.patch) != (1, 0, 0)
        || body.content.0.len() != 64
        || !body.content.0.bytes().all(|b| b.is_ascii_hexdigit())
        || catalogue.is_empty()
    {
        return Err(SourceTypeRenderErrorV1::Rejected(wire_error(
            TargetResourceReadErrorV1::HelperMismatch,
        )));
    }
    let mut leaves = Vec::new();
    charge(catalogue.len() as u64 + 2)?;
    leaves
        .try_reserve_exact(catalogue.len())
        .map_err(|_| allocation())?;
    for leaf in catalogue {
        leaves.push(text(leaf, charge)?);
    }
    let revision = revision(spec, component, charge)?;
    let algorithm_revision = Revision {
        component: text(&revision.component, charge)?,
        major: revision.major,
        minor: revision.minor,
        patch: revision.patch,
        content: Digest(text(&revision.content.0, charge)?),
    };
    Ok(HelperContract {
        id: text(id, charge)?,
        revision,
        public_entry: text("LwyApp::Cpp", charge)?,
        symbols: symbols(charge)?,
        algorithm_revision,
        data_revisions: vec![body],
        catalogue_leaves: leaves,
        transitive: vec![],
    })
}

pub(in crate::semantic::render::cpp) fn insert_helper_symbol(
    symbols: &mut Vec<HelperSymbol>,
    symbol: HelperSymbol,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let (mut low, mut high) = (0, symbols.len());
    while low < high {
        let mid = low + (high - low) / 2;
        charge((symbol.id.len() + symbols[mid].id.len()) as u64)?;
        match symbols[mid].id.cmp(&symbol.id) {
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
            std::cmp::Ordering::Equal => {
                return Err(SourceTypeRenderErrorV1::Rejected(wire_error(
                    TargetResourceReadErrorV1::DuplicateKey,
                )));
            }
        }
    }
    charge((symbols.len() - low + 1) as u64)?;
    symbols.try_reserve(1).map_err(|_| allocation())?;
    symbols.insert(low, symbol);
    Ok(())
}
