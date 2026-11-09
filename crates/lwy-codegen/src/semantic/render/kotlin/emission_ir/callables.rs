//! Actual typed ordinary callable argument products, with no Source issuer authority.
use super::*;
use crate::semantic::symbol::{EmittedSymbol, SymbolRole, TypeSymbol};

/// One actual typed callable argument property in original parameter order.
pub struct KotlinCallableArgumentV1 {
    /// Original concrete type and ownership.
    pub parameter: TargetParameterV1,
    /// Actual TupleMember property in the argument owner.
    pub target: EmittedSymbol,
}
/// Actual storage declarations for an ordinary callable's physical argument product.
pub struct KotlinCallableOwnerV1 {
    /// Original callable graph type.
    pub ty: TypeId,
    /// Actual callable type alias.
    pub value: EmittedSymbol,
    /// Actual marker for the physical argument tuple; it has no Source nominal identity.
    pub marker: EmittedSymbol,
    /// Actual private-constructor typed argument owner.
    pub owner: EmittedSymbol,
    /// Actual owner declaration range.
    pub span: ByteRange,
    /// Actual internal owner construction method.
    pub create: EmittedSymbol,
    /// Actual argument TupleDefinition property.
    pub definition: EmittedSymbol,
    /// Original ordered parameters and their actual member-token properties.
    pub arguments: Vec<KotlinCallableArgumentV1>,
    /// Original return graph type of the actual prepared invocation.
    pub returns: TypeId,
    /// Actual typed activation preparation declaration, before child argument evaluation.
    pub prepare: EmittedSymbol,
    /// Actual activation preparation declaration range.
    pub prepare_span: ByteRange,
    /// Actual typed prepared-invocation retirement declaration.
    pub retire: EmittedSymbol,
    /// Actual prepared-invocation retirement declaration range.
    pub retire_span: ByteRange,
}
pub(in crate::semantic::render::kotlin) struct CallableDeclaration {
    pub owner: KotlinCallableOwnerV1,
    pub artifact: Digest,
}

pub(super) fn matches(
    owner: &KotlinCallableOwnerV1,
    operation: &TypeOperationV1,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    if operation.type_id != owner.ty
        || operation.role != ValueOperationRoleV1::CallableEntry
        || operation.signature.parameters.len() != owner.arguments.len() + 1
        || !matches!(operation.signature.returns, TargetTypeRefV1::Graph(id) if id == owner.returns)
    {
        return Ok(false);
    }
    let receiver = &operation.signature.parameters[0];
    if receiver.ownership != Ownership::Borrow
        || !matches!(receiver.r#type,TargetTypeRefV1::Graph(id) if id==owner.ty)
    {
        return Ok(false);
    }
    for (actual, expected) in operation.signature.parameters[1..]
        .iter()
        .zip(&owner.arguments)
    {
        work.unit()?;
        if actual.ownership != expected.parameter.ownership
            || actual.r#type != expected.parameter.r#type
        {
            return Ok(false);
        }
    }
    Ok(true)
}

impl KotlinTargetEmissionV1<'_> {
    /// Lend an actual emitted callable owner on the original Work before final assembly.
    /// Copied symbols reject; no runtime signature, entry token or Source proof is issued.
    pub fn draft_callable(
        &self,
        symbol: &TypeSymbol,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&KotlinCallableOwnerV1, SourceTypeRenderErrorV1> {
        self.draft_types(work)?;
        let mut original = false;
        for actual in &self.types.rendered.symbols {
            work.unit()?;
            if std::ptr::eq(actual, symbol) {
                original = true;
                break;
            }
        }
        if !original || symbol.key.role != SymbolRole::Type {
            return work.reject(driver::wire_error(E::RequestMismatch));
        }
        for declaration in &self.callables {
            work.unit()?;
            let owner = &declaration.owner;
            if owner.ty != symbol.key.ty
                || !owners::same_target(&owner.value, &symbol.target, work)?
            {
                continue;
            }
            for artifact in &self.types.rendered.files {
                work.unit()?;
                if same(&artifact.path, &owner.owner.artifact, work)? {
                    if !same(&artifact.content.0, &declaration.artifact.0, work)?
                        || owner.span.start >= owner.span.end
                        || owner.span.end > artifact.bytes.len() as u64
                        || owner.prepare_span.start >= owner.prepare_span.end
                        || owner.prepare_span.end > artifact.bytes.len() as u64
                        || owner.retire_span.start >= owner.retire_span.end
                        || owner.retire_span.end > artifact.bytes.len() as u64
                        || !same(&owner.prepare.artifact, &artifact.path, work)?
                        || !same(&owner.retire.artifact, &artifact.path, work)?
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
