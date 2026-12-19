//! Actual Rust declaration locations on the original preparation attempt.
mod assembly;
pub(super) mod ordinary_registration;
use crate::semantic::{
    graph::{Digest, TypeId},
    render_control::SourceTypeRenderErrorV1,
    request::{ByteRange, TypeEmissionRequest},
    target_resource::{PreparedTargetTypesV1, SourceTargetWorkV1, WorkIdentity},
    target_types::{TargetTypeRefV1, TargetTypesV1, TypeOperationV1, ValueOperationRoleV1},
};
pub use assembly::RustSourceSetupV1;
pub use ordinary_registration::{RustOrdinaryRegistrationViewV1, RustOrdinaryTypeWitnessViewV1};

/// Actual implicit parameter owners printed by the Rust writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RustContextV1 {
    /// No implicit arguments.
    None,
    /// Original Work.
    Work,
    /// Original Work and generated Entries.
    WorkEntries,
    /// Original Work, Store and generated Entries.
    WorkStoreEntries,
    /// Method on generated Entries, with the original selected CallContext.
    CallEntries,
    /// Owned implicit typed construction packet, with recorded open/stage/finish methods.
    ConstructionFrame,
}
/// Physical return envelope emitted by the Rust declaration writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RustResultV1 {
    /// The original Store/Work ordinary HostCall<T>.
    HostCall,
    /// Ordinary projection may have no payload for the selected union case.
    HostCallOptional,
    /// The original selected CallContext's BindingCall<T>.
    BindingCall,
    /// Allocation-free explicit release.
    Release,
}
pub(in crate::semantic::render::rust) struct DeclarationDraft {
    pub ty: TypeId,
    pub role: ValueOperationRoleV1,
    pub member: Option<String>,
    pub span: ByteRange,
    pub result: RustResultV1,
    pub context: RustContextV1,
}
pub(super) struct Declaration {
    pub operation: TypeOperationV1,
    pub span: ByteRange,
    pub result: RustResultV1,
    pub context: RustContextV1,
    pub artifact: Digest,
}
/// Actual emitted declaration facts; no loader or Source/runtime authority is issued.
pub struct RustOperationViewV1<'a> {
    /// Independently planned operation joined to its actual declaration.
    pub operation: &'a TypeOperationV1,
    /// Exact declaration range, recorded during emission before hashing the artifact.
    pub span: ByteRange,
    /// Physical result envelope.
    pub result: RustResultV1,
    /// Actual implicit parameter owners.
    pub context: RustContextV1,
    /// Actual stable typed construction frame, if emitted for this operation.
    pub construction: Option<&'a super::construction::RustConstructionV1>,
}
/// Private renderer output tied to the original request and Work identity.
pub struct RustTargetEmissionV1<'a> {
    pub(super) entry: String,
    pub(super) request: &'a TypeEmissionRequest,
    pub(super) types: TargetTypesV1,
    pub(super) declarations: Vec<Declaration>,
    pub(super) constructions: Vec<super::construction::RustConstructionV1>,
    pub(super) ordinary_factory: ordinary_registration::OrdinaryFactory,
    pub(super) attempt: WorkIdentity,
}
impl RustTargetEmissionV1<'_> {
    /// Borrow the actual original request under its preparation attempt.
    pub fn request_with_work(
        &self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&TypeEmissionRequest, SourceTypeRenderErrorV1> {
        work.check_identity(&self.attempt)?;
        if !std::ptr::eq(self.request, work.request()) {
            return Err(rejected());
        }
        work.poll()?;
        Ok(self.request)
    }

    /// Actual package files and operation plan. Preparation/finalization remain separate.
    pub fn types(&self) -> &TargetTypesV1 {
        &self.types
    }

    /// Read an actual construction packet for a joined original graph type. The
    /// caller must still retain the full source operation closure before admission.
    pub fn construction_with_work_v1(
        &self,
        ty: TypeId,
        member: Option<&str>,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&super::construction::RustConstructionV1, SourceTypeRenderErrorV1> {
        work.check_identity(&self.attempt)?;
        if !std::ptr::eq(self.request, work.request()) {
            return Err(rejected());
        }
        let view = prepared.read_with_work(work)?;
        let mut found = None;
        for frame in &self.constructions {
            work.unit()?;
            let member_matches = match (member, frame.member.as_deref()) {
                (None, None) => true,
                (Some(a), Some(b)) => same(a, b, work)?,
                _ => false,
            };
            if frame.projection || frame.ty != ty || !member_matches {
                continue;
            }
            if found.is_some() {
                return Err(rejected());
            }
            let mut artifact_matches = false;
            for file in &view.types.rendered.files {
                if same(&file.path, &frame.frame.artifact, work)? {
                    artifact_matches = file.content == frame.artifact
                        && frame.span.start < frame.span.end
                        && frame.span.end <= file.bytes.len() as u64;
                }
            }
            if !artifact_matches {
                return Err(rejected());
            }
            found = Some(frame);
        }
        work.poll()?;
        found.ok_or_else(rejected)
    }

    /// Resolve an original prepared operation to its recorded declaration and artifact bytes.
    pub fn operation(
        &self,
        operation: &TypeOperationV1,
        prepared: &PreparedTargetTypesV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<RustOperationViewV1<'_>, SourceTypeRenderErrorV1> {
        work.check_identity(&self.attempt)?;
        if !std::ptr::eq(self.request, work.request()) {
            return Err(rejected());
        }
        let view = prepared.read_with_work(work)?;
        let mut original = false;
        for actual in &view.types.api.operations {
            work.unit()?;
            original |= std::ptr::eq(actual, operation);
        }
        if !original {
            return Err(rejected());
        }
        for declaration in &self.declarations {
            work.unit()?;
            if !same_operation(&declaration.operation, operation, work)? {
                continue;
            }
            for file in &view.types.rendered.files {
                if !same(&file.path, &operation.target.artifact, work)? {
                    continue;
                }
                if declaration.artifact != file.content
                    || declaration.span.start >= declaration.span.end
                    || declaration.span.end > file.bytes.len() as u64
                {
                    return Err(rejected());
                }
                let mut construction = None;
                for frame in &self.constructions {
                    work.unit()?;
                    if frame.ty != operation.type_id {
                        continue;
                    }
                    let member =
                        if operation.role == ValueOperationRoleV1::Update && frame.base.is_some() {
                            true
                        } else {
                            match (&frame.member, &operation.member) {
                                (None, None) => true,
                                (Some(a), Some(b)) => same(a, b, work)?,
                                _ => false,
                            }
                        };
                    if !member {
                        continue;
                    }
                    let matching_role = if frame.projection {
                        operation.role == ValueOperationRoleV1::Project
                            && operation.member.is_none()
                            && declaration.context == RustContextV1::WorkEntries
                    } else {
                        matches!(
                            operation.role,
                            ValueOperationRoleV1::Make
                                | ValueOperationRoleV1::CaseMake
                                | ValueOperationRoleV1::Update
                        )
                    };
                    if !matching_role {
                        continue;
                    }
                    let mut matched = false;
                    for artifact in &view.types.rendered.files {
                        if same(&artifact.path, &frame.frame.artifact, work)? {
                            matched = artifact.content == frame.artifact
                                && frame.span.start < frame.span.end
                                && frame.span.end <= artifact.bytes.len() as u64;
                            break;
                        }
                    }
                    if !matched || construction.is_some() {
                        return Err(rejected());
                    }
                    construction = Some(frame);
                }
                work.poll()?;
                return Ok(RustOperationViewV1 {
                    operation: &declaration.operation,
                    span: declaration.span.clone(),
                    result: declaration.result,
                    context: declaration.context,
                    construction,
                });
            }
            return Err(rejected());
        }
        Err(rejected())
    }
}
fn rejected() -> SourceTypeRenderErrorV1 {
    SourceTypeRenderErrorV1::Rejected(crate::semantic::render::rust::admission::rejected(
        crate::semantic::target_resource::TargetResourceReadErrorV1::ProjectionMismatch,
    ))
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
