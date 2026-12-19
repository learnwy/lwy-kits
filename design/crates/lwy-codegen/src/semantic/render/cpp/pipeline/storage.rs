//! Actual physical storage declarations, issued by the same C++ type writer.
use crate::semantic::{graph::*, render_control::*, request::*, symbol::*, target_resource::*};
pub(in crate::semantic::render::cpp) struct StorageDeclaration {
    pub ty: TypeId,
    pub tag: EmittedSymbol,
    pub witness: EmittedSymbol,
    pub root: EmittedSymbol,
}
/// Original generated root's actual private marker and bound storage accessor.
pub struct CppStorageViewV1<'a> {
    /// Original graph type whose physical storage was emitted.
    pub ty: TypeId,
    /// Private marker declared inside the emitted root carrier.
    pub tag: &'a EmittedSymbol,
    /// Storage-witness accessor declared by the emitted Types owner.
    pub witness: &'a EmittedSymbol,
    /// Native root member declared by the emitted carrier.
    pub root: &'a EmittedSymbol,
}
impl super::emission_ir::CppTargetEmissionV1<'_> {
    /// Authenticate storage declarations against the original prepared type symbol.
    pub fn storage_type(
        &self,
        symbol: &TypeSymbol,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CppStorageViewV1<'_>, SourceTypeRenderErrorV1> {
        let actual = self.type_symbol(symbol, prepared, work)?;
        if actual.key.role != SymbolRole::Type || actual.key.member.is_some() {
            return work.reject(super::driver::wire_error(
                TargetResourceReadErrorV1::MissingReference,
            ));
        }
        for storage in &self.storage {
            work.unit()?;
            if storage.ty == actual.key.ty {
                return Ok(CppStorageViewV1 {
                    ty: storage.ty,
                    tag: &storage.tag,
                    witness: &storage.witness,
                    root: &storage.root,
                });
            }
        }
        work.reject(super::driver::wire_error(
            TargetResourceReadErrorV1::MissingReference,
        ))
    }
}
pub(in crate::semantic::render::cpp) fn declarations(
    r: &TypeEmissionRequest,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<StorageDeclaration>, SourceTypeRenderErrorV1> {
    work.admit_items(r.graph.nodes.len() as u64)?;
    let mut out = Vec::new();
    out.try_reserve_exact(r.graph.nodes.len()).map_err(|_| {
        SourceTypeRenderErrorV1::Rejected(super::driver::wire_error(
            TargetResourceReadErrorV1::Limit,
        ))
    })?;
    for node in &r.graph.nodes {
        let digits = node.id.0.checked_ilog10().map_or(1, |n| u64::from(n) + 1);
        let bytes = 3 * ("lwy_generated".len() + "include/lwy-generated/types.hpp".len())
            + "Types".len()
            + "tag".len()
            + "root_".len()
            + "storage_T".len();
        work.admit_items(bytes as u64 + 2 * (1 + digits) + digits)?;
        out.push(StorageDeclaration {
            ty: node.id,
            tag: EmittedSymbol {
                module: vec!["lwy_generated".into(), format!("T{}", node.id.0)],
                name: "tag".into(),
                artifact: "include/lwy-generated/types.hpp".into(),
            },
            root: EmittedSymbol {
                module: vec!["lwy_generated".into(), format!("T{}", node.id.0)],
                name: "root_".into(),
                artifact: "include/lwy-generated/types.hpp".into(),
            },
            witness: EmittedSymbol {
                module: vec!["lwy_generated".into(), "Types".into()],
                name: format!("storage_T{}", node.id.0),
                artifact: "include/lwy-generated/types.hpp".into(),
            },
        });
    }
    Ok(out)
}
