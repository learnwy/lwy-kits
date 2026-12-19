//! Actual Kotlin declaration ABI, retained separately from executable/runtime authority.
use super::driver;
mod owners;
mod draft;
mod module;
mod factory;
mod callables;
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::*,
    target_resource::{PreparedTargetTypesV1, SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(super) use callables::CallableDeclaration;
pub use callables::{KotlinCallableArgumentV1, KotlinCallableOwnerV1};
pub(super) use owners::OwnerDeclaration;
pub use owners::{KotlinOwnerFieldV1, KotlinValueOwnerV1};

/// Physical implicit context printed by the Kotlin writer, not an element-family admission list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KotlinContextV1 {
    /// No implicit context.
    None,
    /// Original APP ValueStore.
    Store,
    /// Original APP Work.
    Work,
    /// Explicit host-seeded ordinary collection port.
    Collections,
}

/// Physical result envelope of an actual emitted Kotlin declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KotlinResultV1 {
    /// Call<T>.
    Call,
    /// Call<Verdict<T,E>>, with the actual existing public error declaration.
    CallVerdict,
    /// Verdict<T,E>.
    Verdict,
    /// Immediate T.
    Value,
    /// Existing explicit ordinary release Verdict<Unit,Misuse>.
    Release,
}

/// One actual typed stage method. The original logical parameter is consumed at this stage.
pub struct KotlinConstructionStageV1 {
    /// Original logical parameter consumed by this stage.
    pub parameter: TargetParameterV1,
    /// Actual stage declaration.
    pub target: crate::semantic::symbol::EmittedSymbol,
    /// Exact declaration byte range.
    pub span: ByteRange,
}

/// Concrete arguments printed by the actual construction opener.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KotlinConstructionInputV1 {
    /// Original generated nominal/tuple owner.
    Owner,
    /// Original Store plus this original graph element's witness.
    StoreWitness(TypeId),
}

/// Physical construction ABI, recorded from actual Kotlin declarations. The flat logical
/// signature remains unchanged; no JVM method with an unbounded parameter list is invented.
pub struct KotlinConstructionV1 {
    /// Actual opening parameter projection.
    pub input: KotlinConstructionInputV1,
    /// Actual storage owner class.
    pub owner: crate::semantic::symbol::EmittedSymbol,
    /// Actual owner declaration byte range.
    pub owner_span: ByteRange,
    /// Actual frame-opening declaration.
    pub begin: crate::semantic::symbol::EmittedSymbol,
    /// Actual opening declaration byte range.
    pub begin_span: ByteRange,
    /// Original parameter order, with one acquisition per stage.
    pub stages: Vec<KotlinConstructionStageV1>,
    /// Actual explicit frame retirement declaration.
    pub abort: crate::semantic::symbol::EmittedSymbol,
    /// Actual retirement declaration byte range.
    pub abort_span: ByteRange,
}

/// Read-only actual declaration facts; these do not authorize loading or private Source access.
pub struct KotlinOperationViewV1<'a> {
    /// Original immutable operation emitted with this declaration.
    pub operation: &'a TypeOperationV1,
    /// Exact UTF-8 declaration span.
    pub span: ByteRange,
    /// Actual physical context owner.
    pub context: KotlinContextV1,
    /// Actual physical result wrapper.
    pub result: KotlinResultV1,
    /// Original graph witness parameters printed before the logical value parameters.
    pub witnesses: &'a [TypeId],
    /// Present only when the actual writer emitted an explicit staged construction.
    pub construction: Option<&'a KotlinConstructionV1>,
    /// Actual typed packet projection when the declaration takes one argument product.
    pub invocation: Option<&'a KotlinCallableOwnerV1>,
}

/// Actual source declaration recorded before its containing artifact is hashed.
pub(super) struct DeclarationDraft {
    pub construction: Option<KotlinConstructionV1>,
    pub operation: TypeOperationV1,
    pub span: ByteRange,
    pub witnesses: Vec<TypeId>,
    pub context: KotlinContextV1,
    pub result: KotlinResultV1,
}

pub(super) struct Declaration {
    pub operation: TypeOperationV1,
    pub span: ByteRange,
    pub context: KotlinContextV1,
    pub result: KotlinResultV1,
    pub artifact: Digest,
    pub construction: Option<KotlinConstructionV1>,
    pub witnesses: Vec<TypeId>,
    pub invocation: Option<TypeId>,
}

/// Immutable source-emitter result. Assembly may borrow `types()`; raw DTO replacements are checked.
pub struct KotlinTargetEmissionV1<'a> {
    request: &'a TypeEmissionRequest,
    types: TargetTypesV1,
    package: NativePackageRef,
    factory: Option<factory::Selection>,
    declarations: Vec<Declaration>,
    owners: Vec<OwnerDeclaration>,
    callables: Vec<CallableDeclaration>,
    attempt: crate::semantic::target_resource::WorkIdentity,
}

impl<'a> KotlinTargetEmissionV1<'a> {
    pub(super) fn new(
        request: &'a TypeEmissionRequest,
        types: TargetTypesV1,
        package: NativePackageRef,
        declarations: Vec<Declaration>,
        owners: Vec<OwnerDeclaration>,
        callables: Vec<CallableDeclaration>,
        attempt: crate::semantic::target_resource::WorkIdentity,
    ) -> Self {
        Self {
            request,
            types,
            package,
            factory: None,
            declarations,
            owners,
            callables,
            attempt,
        }
    }
    /// Actual ordinary output for the existing shared preparation owner.
    pub fn types(&self) -> &TargetTypesV1 {
        &self.types
    }

    /// Read only an operation borrowed from this actual prepared assembly, on its original Work.
    pub fn operation(
        &self,
        operation: &TypeOperationV1,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<KotlinOperationViewV1<'_>, SourceTypeRenderErrorV1> {
        work.poll()?;
        work.check_identity(&self.attempt)?;
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(driver::wire_error(E::RequestMismatch));
        }
        let view = prepared.read_with_work(work)?;
        let mut original = false;
        for candidate in &view.types.api.operations {
            work.unit()?;
            if std::ptr::eq(candidate, operation) {
                original = true;
                break;
            }
        }
        if !original {
            return work.reject(driver::wire_error(E::RequestMismatch));
        }
        self.operation_in(operation, view.types, work)
    }

    fn operation_in(
        &self,
        operation: &TypeOperationV1,
        types: &TargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<KotlinOperationViewV1<'_>, SourceTypeRenderErrorV1> {
        for declaration in &self.declarations {
            work.unit()?;
            if !same_operation(&declaration.operation, operation, work)? {
                continue;
            }
            let mut artifact_matches = false;
            for artifact in &types.rendered.files {
                work.unit()?;
                if same(&artifact.path, &operation.target.artifact, work)? {
                    artifact_matches = same(&artifact.content.0, &declaration.artifact.0, work)?
                        && declaration.span.start <= declaration.span.end
                        && declaration.span.end <= artifact.bytes.len() as u64;
                    if let Some(construction) = &declaration.construction {
                        artifact_matches &= construction_matches(
                            construction,
                            operation,
                            artifact.bytes.len() as u64,
                            work,
                        )?;
                    }
                    break;
                }
            }
            if !artifact_matches {
                return work.reject(driver::wire_error(E::Integrity));
            }
            work.poll()?;
            let invocation = if let Some(id) = declaration.invocation {
                let mut selected = None;
                for actual in &self.callables {
                    work.unit()?;
                    if actual.owner.ty == id
                        && same(&actual.artifact.0, &declaration.artifact.0, work)?
                    {
                        selected = Some(&actual.owner);
                        break;
                    }
                }
                let selected = selected.ok_or_else(|| {
                    SourceTypeRenderErrorV1::Rejected(driver::wire_error(E::MissingReference))
                })?;
                if !callables::matches(selected, &declaration.operation, work)? {
                    return work.reject(driver::wire_error(E::ProjectionMismatch));
                }
                Some(selected)
            } else {
                None
            };
            return Ok(KotlinOperationViewV1 {
                operation: &declaration.operation,
                span: declaration.span.clone(),
                context: declaration.context,
                result: declaration.result,
                construction: declaration.construction.as_ref(),
                witnesses: &declaration.witnesses,
                invocation,
            });
        }
        work.reject(driver::wire_error(E::MissingReference))
    }
}

fn construction_matches(
    construction: &KotlinConstructionV1,
    operation: &TypeOperationV1,
    bytes: u64,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    if !matches!(
        operation.role,
        ValueOperationRoleV1::Make | ValueOperationRoleV1::CaseMake
    ) || construction.stages.len() != operation.signature.parameters.len()
    {
        return Ok(false);
    }
    if let KotlinConstructionInputV1::StoreWitness(element) = construction.input {
        let mut matched = false;
        for node in &work.request().graph.nodes {
            work.unit()?;
            if node.id == operation.type_id {
                matched = matches!(node.shape, TypeShape::Array { element: actual, .. } if actual == element);
                break;
            }
        }
        if !matched {
            return Ok(false);
        }
    }
    let span = |value: &ByteRange| value.start < value.end && value.end <= bytes;
    for (target, range) in [
        (&construction.owner, &construction.owner_span),
        (&construction.begin, &construction.begin_span),
        (&construction.abort, &construction.abort_span),
    ] {
        work.unit()?;
        if !span(range) || !same(&target.artifact, &operation.target.artifact, work)? {
            return Ok(false);
        }
    }
    for (stage, parameter) in construction
        .stages
        .iter()
        .zip(&operation.signature.parameters)
    {
        work.unit()?;
        let same_type = matches!((&stage.parameter.r#type, &parameter.r#type),
            (TargetTypeRefV1::Graph(a), TargetTypeRefV1::Graph(b)) if a == b);
        if stage.parameter.ownership != parameter.ownership
            || !same_type
            || !span(&stage.span)
            || !same(&stage.target.artifact, &operation.target.artifact, work)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn same(
    a: &str,
    b: &str,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    Ok(work.compare_bytes(a.as_bytes(), b.as_bytes())?.is_eq())
}

fn same_operation(
    a: &TypeOperationV1,
    b: &TypeOperationV1,
    work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    work.unit()?;
    if a.type_id != b.type_id
        || a.role != b.role
        || a.visibility != b.visibility
        || a.return_ownership != b.return_ownership
        || a.signature.context != b.signature.context
        || a.signature.convention != b.signature.convention
        || a.signature.return_ownership != b.signature.return_ownership
        || a.signature.parameters.len() != b.signature.parameters.len()
        || a.ownership.len() != b.ownership.len()
        || a.target.module.len() != b.target.module.len()
    {
        return Ok(false);
    }
    match (&a.member, &b.member) {
        (None, None) => {}
        (Some(a), Some(b)) if same(a, b, work)? => {}
        _ => return Ok(false),
    }
    if !same(&a.target.name, &b.target.name, work)?
        || !same(&a.target.artifact, &b.target.artifact, work)?
    {
        return Ok(false);
    }
    for (a, b) in a.target.module.iter().zip(&b.target.module) {
        if !same(a, b, work)? {
            return Ok(false);
        }
    }
    for (a, b) in a.ownership.iter().zip(&b.ownership) {
        work.unit()?;
        if a != b {
            return Ok(false);
        }
    }
    // Current ordinary writer emits Graph references only. A foreign Library replacement never matches.
    let graph = |a: &TargetTypeRefV1, b: &TargetTypeRefV1| matches!((a, b), (TargetTypeRefV1::Graph(a), TargetTypeRefV1::Graph(b)) if a == b);
    if !graph(&a.signature.returns, &b.signature.returns) {
        return Ok(false);
    }
    for (a, b) in a.signature.parameters.iter().zip(&b.signature.parameters) {
        work.unit()?;
        if a.ownership != b.ownership || !graph(&a.r#type, &b.r#type) {
            return Ok(false);
        }
    }
    Ok(true)
}
