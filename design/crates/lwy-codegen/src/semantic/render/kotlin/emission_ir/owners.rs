//! Actual private setup declarations, borrowed on the original prepared request/attempt.
use super::*;
use crate::semantic::symbol::{EmittedSymbol, SymbolRole, TypeSymbol};

/// One actual typed member-token property in original case/field order.
pub struct KotlinOwnerFieldV1 {
    /// Original case ordinal.
    pub case: usize,
    /// Original field ordinal within that case.
    pub field: usize,
    /// Actual field graph type, including Presence where applicable.
    pub ty: TypeId,
    /// Typed member-token property written into the owner.
    pub target: EmittedSymbol,
}
/// Actual generated storage owner. These declaration facts do not issue private tokens.
pub struct KotlinValueOwnerV1 {
    /// Original graph type.
    pub ty: TypeId,
    /// Actual generated value class.
    pub value: EmittedSymbol,
    /// Actual generated storage owner class.
    pub owner: EmittedSymbol,
    /// Owner declaration byte range.
    pub owner_span: ByteRange,
    /// Tuple marker or nominal value class used by the SDK definition.
    pub marker: EmittedSymbol,
    /// Private-module owner constructor.
    pub create: EmittedSymbol,
    /// Actual representation adapter declaration.
    pub representation: EmittedSymbol,
    /// Typed witness property initialized by the generated factory.
    pub witness: EmittedSymbol,
    /// Actual SDK definition property.
    pub definition: EmittedSymbol,
    /// Member-token properties in original case and field order.
    pub fields: Vec<KotlinOwnerFieldV1>,
    /// Actual case-token properties in original case order.
    pub cases: Vec<EmittedSymbol>,
    /// Lawful equality selected by this actual graph writer.
    pub equality: bool,
    /// Lawful hash-key protocol selected by this actual graph writer.
    pub key: bool,
    /// Lawful ordering selected by this actual graph writer.
    pub order: bool,
}
pub(in crate::semantic::render::kotlin) struct OwnerDeclaration {
    pub owner: KotlinValueOwnerV1,
    pub artifact: Digest,
}

impl KotlinTargetEmissionV1<'_> {
    /// Lend actual setup declarations for a type symbol from this original prepared output.
    pub fn owner(
        &self,
        symbol: &TypeSymbol,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&KotlinValueOwnerV1, SourceTypeRenderErrorV1> {
        work.poll()?;
        work.check_identity(&self.attempt)?;
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(driver::wire_error(E::RequestMismatch));
        }
        let view = prepared.read_with_work(work)?;
        let mut original = false;
        for actual in &view.types.rendered.symbols {
            work.unit()?;
            if std::ptr::eq(actual, symbol) {
                original = true;
                break;
            }
        }
        if !original || symbol.key.role != SymbolRole::Type {
            return work.reject(driver::wire_error(E::RequestMismatch));
        }
        self.owner_in(symbol, view.types, work)
    }
    pub(super) fn owner_in(
        &self,
        symbol: &TypeSymbol,
        types: &TargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&KotlinValueOwnerV1, SourceTypeRenderErrorV1> {
        for declaration in &self.owners {
            work.unit()?;
            let owner = &declaration.owner;
            if owner.ty != symbol.key.ty || !same_target(&owner.value, &symbol.target, work)? {
                continue;
            }
            for artifact in &types.rendered.files {
                work.unit()?;
                if same(&artifact.path, &owner.owner.artifact, work)? {
                    if !same(&artifact.content.0, &declaration.artifact.0, work)?
                        || owner.owner_span.start >= owner.owner_span.end
                        || owner.owner_span.end > artifact.bytes.len() as u64
                    {
                        return work.reject(driver::wire_error(E::Integrity));
                    }
                    work.poll()?;
                    return Ok(owner);
                }
            }
            return work.reject(driver::wire_error(E::Integrity));
        }
        work.reject(driver::wire_error(E::MissingReference))
    }
}
pub(super) fn same_target(
    a: &EmittedSymbol,
    b: &EmittedSymbol,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    if a.module.len() != b.module.len()
        || !same(&a.name, &b.name, work)?
        || !same(&a.artifact, &b.artifact, work)?
    {
        return Ok(false);
    }
    for (a, b) in a.module.iter().zip(&b.module) {
        work.unit()?;
        if !same(a, b, work)? {
            return Ok(false);
        }
    }
    Ok(true)
}
