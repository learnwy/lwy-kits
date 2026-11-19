//! Immutable typed statement evidence, separate from candidate/actual associations.
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::{graph::*, request::ByteRange, target_types::*};

/// One actual typed attachment statement, retained by the source producer.
///
/// Private fields prevent association callers from relabelling the source receiver,
/// selected cell or range. This value grants no runtime or loan authority.
pub struct GeneratedPrivateHashCallV1<'a> {
    pub(in crate::semantic::target_binding_plan) collection: TypeId,
    pub(in crate::semantic::target_binding_plan) receiver: TypeId,
    pub(in crate::semantic::target_binding_plan) kind: GeneratedPrivateHashConsumerKindV1,
    pub(in crate::semantic::target_binding_plan) factory: TargetSymbol,
    pub(in crate::semantic::target_binding_plan) member_path: Vec<String>,
    pub(in crate::semantic::target_binding_plan) attachment: &'a TargetHelperBindingV1,
    pub(in crate::semantic::target_binding_plan) span: ByteRange,
    pub(in crate::semantic::target_binding_plan) statement: Vec<u8>,
}

impl<'a> GeneratedPrivateHashCallV1<'a> {
    /// Crate source producers supply original typed operands and their emitted text.
    #[expect(
        clippy::too_many_arguments,
        reason = "One source-node constructor keeps all original call operands explicit and association records cannot construct it externally."
    )]
    pub(crate) fn from_emission(
        collection: TypeId,
        receiver: TypeId,
        kind: GeneratedPrivateHashConsumerKindV1,
        factory: TargetSymbol,
        member_path: Vec<String>,
        attachment: &'a TargetHelperBindingV1,
        span: ByteRange,
        statement: Vec<u8>,
    ) -> Self {
        Self {
            collection,
            receiver,
            kind,
            factory,
            member_path,
            attachment,
            span,
            statement,
        }
    }

    pub(crate) fn span_mut(&mut self) -> &mut ByteRange {
        &mut self.span
    }
}
