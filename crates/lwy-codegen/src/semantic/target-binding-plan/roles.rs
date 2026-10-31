//! Adapter plumbing remains outside language TypeShape and DeclType.
use crate::semantic::{graph::*, request::*, target_types::*};
/// Exact adapter role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingRoleKindV1 {
    /// Immediate call.
    Call,
    /// Begin framed call.
    Begin,
    /// Resume exact typed channel.
    Resume,
    /// Suppress results and begin cancellation.
    Cancel,
    /// Runtime-issued quiescence acknowledgement.
    Ack,
}
/// Adapter parameter after the implicit context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingParameterV1 {
    /// Actual source value or finite syntax operand.
    Source {
        /// Concrete type.
        r#type: TargetTypeRefV1,
        /// Checked ownership.
        ownership: Ownership,
    },
    /// Operation-indexed helper frame capability.
    HelperFrame,
    /// Operation-indexed callback return sum.
    CallbackReturn,
    /// Operation-indexed runtime event sum.
    ResumeEvent,
    /// Operation-indexed runtime acknowledgement.
    CancellationAck,
    /// Last continuation argument for runtime convention only.
    Activation {
        /// Actual checked frame layout.
        frame: RenderSymbolId,
        /// Exact source result.
        result: TargetTypeRefV1,
        /// Exact result ownership.
        return_ownership: ReturnOwnership,
    },
}
/// Exact adapter result family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingReturnV1 {
    /// Immediate outer containment.
    Call {
        /// Source result.
        result: TargetTypeRefV1,
        /// Source result ownership.
        ownership: ReturnOwnership,
    },
    /// Typed callback helper continuation.
    HelperStep {
        /// Source result.
        result: TargetTypeRefV1,
        /// Source result ownership.
        ownership: ReturnOwnership,
    },
    /// Shared runtime scheduler action.
    FrameAction,
    /// Original-owner cleanup state.
    CleanupStep,
}
/// The binding adapter always receives the implicit runtime call context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingEntryContextV1 {
    /// Runtime-issued borrowed context; never a source Named type.
    Call,
}
/// Concrete context-first adapter ABI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingEntrySignatureV1 {
    /// Must be Call; no fake source context type.
    pub context: BindingEntryContextV1,
    /// Ordered parameters after context.
    pub parameters: Vec<BindingParameterV1>,
    /// Exact control/result family.
    pub returns: BindingReturnV1,
}
/// One returned actual adapter entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingRoleV1 {
    /// Closed role.
    pub role: BindingRoleKindV1,
    /// Actual target entry and package.
    pub target: TargetSymbol,
    /// Exact selected boundary.
    pub abi: BoundaryAbi,
    /// Concrete adapter ABI.
    pub signature: BindingEntrySignatureV1,
}
/// Exact typed channel payload, resolved before runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The accepted neutral DTO owns complete signature fields directly; the Wire owner meters allocation and disposes recursive values iteratively."
)]
pub enum BindingChannelPayloadV1 {
    /// Checked source callable channel.
    SourceCallback {
        /// Fully concrete source signature.
        signature: DeclSignature,
        /// Matching projected parameters.
        parameters: Vec<TargetParameterV1>,
        /// Matching result.
        result: TargetTypeRefV1,
        /// Exact ownership.
        return_ownership: ReturnOwnership,
        /// Exact callable type.
        callable_type: TargetTypeRefV1,
    },
    /// Members of an actual admitted public native protocol resource.
    NativeEvent {
        /// Exact protocol revision.
        contract: Revision,
        /// Protocol identity.
        protocol_symbol: String,
        /// Exact completion member.
        completion_member: String,
        /// Exact disposal member.
        disposal_member: String,
    },
}
/// One dense operation-local channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingChannelV1 {
    /// Dense stable logical channel index.
    pub index: u32,
    /// Genuine checked origin.
    pub origin: OriginId,
    /// Complete typed payload relation.
    pub payload: BindingChannelPayloadV1,
}
/// Generated control type role, never a source value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlTypeRoleV1 {
    /// Helper frame.
    HelperFrame,
    /// Callback request sum.
    CallbackRequest,
    /// Callback return sum.
    CallbackReturn,
    /// Runtime event sum.
    ResumeEvent,
    /// Quiescence acknowledgement.
    CancellationAck,
    /// Runtime continuation.
    Activation,
    /// Typed result slot.
    CompletionSlot,
}
/// Actual returned type declaration; no callable-only symbol kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlTypeTargetV1 {
    /// Real package.
    pub package: NativePackageRef,
    /// Ordered target module tokens.
    pub module: Vec<String>,
    /// Actual type token.
    pub name: String,
}
/// One returned operation-specific type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlTypeSymbolV1 {
    /// Closed type role.
    pub role: ControlTypeRoleV1,
    /// Real target type declaration.
    pub target: ControlTypeTargetV1,
}
/// Complete checked frame/channel/type association.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingControlPlanV1 {
    /// Existing checked FrameLayoutV1 symbol.
    pub frame: RenderSymbolId,
    /// Complete dense channels.
    pub channels: Vec<BindingChannelV1>,
    /// Complete returned type symbols in contract order.
    pub types: Vec<ControlTypeSymbolV1>,
}
