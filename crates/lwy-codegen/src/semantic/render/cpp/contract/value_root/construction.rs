//! Finite constructor specializations selected from the original graph, before bytes.
use super::super::helper_metadata::insert_helper_symbol as insert;
use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::semantic::render::cpp) enum ConstructionKind {
    Plain,
    Case,
}
pub(in crate::semantic::render::cpp) struct ConstructionBinding {
    pub kind: ConstructionKind,
    pub arity: usize,
    pub binding: TargetHelperBindingV1,
}
use std::fmt::Write as _;
pub(in crate::semantic::render::cpp) fn name(
    prefix: &str,
    n: usize,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<String, SourceTypeRenderErrorV1> {
    let capacity = prefix.len() + usize::BITS as usize;
    charge(capacity as u64)?;
    let mut out = String::new();
    out.try_reserve_exact(capacity).map_err(|_| allocation())?;
    out.push_str(prefix);
    write!(&mut out, "{n}").map_err(|_| allocation())?;
    Ok(out)
}
fn signature(
    case: bool,
    n: usize,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<DeclSignature, SourceTypeRenderErrorV1> {
    let offset = if case { 2usize } else { 1 };
    let total = n.checked_add(offset).ok_or_else(allocation)?;
    let _ = u32::try_from(total).map_err(|_| allocation())?;
    charge(total as u64 + n as u64)?;
    let mut type_parameters = Vec::new();
    type_parameters
        .try_reserve_exact(total)
        .map_err(|_| allocation())?;
    for i in 0..total {
        type_parameters.push(TypeParameterDecl {
            name: name("T", i, charge)?,
            bounds: vec![],
        });
    }
    let mut parameters = Vec::new();
    parameters.try_reserve_exact(n).map_err(|_| allocation())?;
    for i in 0..n {
        parameters.push(ParameterDecl {
            name: name("p", i, charge)?,
            ty: DeclType::Parameter(u32::try_from(i + offset).map_err(|_| allocation())?),
            ownership: Ownership::Borrow,
        });
    }
    Ok(DeclSignature {
        type_parameters,
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters,
        returns: DeclType::Parameter(0),
        return_ownership: ReturnOwnership::Owned,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    })
}
pub(in crate::semantic::render::cpp) fn symbols(
    graph: &SemanticTypeGraph,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<Vec<HelperSymbol>, SourceTypeRenderErrorV1> {
    charge(graph.nodes.len() as u64)?;
    let mut arities = Vec::new();
    let mut add = |case, n| -> Result<(), SourceTypeRenderErrorV1> {
        charge(arities.len() as u64 + 1)?;
        if !arities.contains(&(case, n)) {
            arities.try_reserve(1).map_err(|_| allocation())?;
            arities.push((case, n));
        }
        Ok(())
    };
    for node in &graph.nodes {
        match &node.shape {
            TypeShape::Tuple(items) => add(false, items.len())?,
            TypeShape::Record { fields, .. } => add(false, fields.len())?,
            TypeShape::Newtype { .. } => add(false, 1)?,
            TypeShape::Enum { cases, .. } if !cases.is_empty() => add(false, 0)?,
            TypeShape::Union { cases, .. } => {
                for case in cases {
                    add(true, case.fields.len())?;
                }
            }
            TypeShape::Option(_)
            | TypeShape::Nullable(_)
            | TypeShape::Presence(_)
            | TypeShape::Outcome { .. } => {
                add(false, 0)?;
                add(false, 1)?;
            }
            TypeShape::Result { .. } => add(false, 1)?,
            _ => {}
        }
    }
    drop(add);
    let mut output = Vec::new();
    for (case, n) in arities {
        let symbol = HelperSymbol {
            id: name(if case { "case_" } else { "construct_" }, n, charge)?,
            signature: signature(case, n, charge)?,
            abi: None,
        };
        insert(&mut output, symbol, charge)?;
    }
    Ok(output)
}
