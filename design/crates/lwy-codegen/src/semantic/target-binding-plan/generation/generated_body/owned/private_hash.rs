//! Metered immutable copies reuse the adapter and declaration owners.
use super::*;
/// Retained actual attachment of one collection to the same private cell.
pub struct GeneratedPrivateHashConsumerV1 {
    collection: TypeId,
    kind: GeneratedPrivateHashConsumerKindV1,
    factory: GeneratedBodyDeclarationV1,
    member_path: Vec<String>,
    attachment: Owned<TargetHelperBindingV1>,
    span: crate::semantic::request::ByteRange,
}
impl GeneratedPrivateHashConsumerV1 {
    /// Original collection Graph identity.
    pub fn collection(&self) -> TypeId {
        self.collection
    }
    /// Actual original key/element use.
    pub fn kind(&self) -> GeneratedPrivateHashConsumerKindV1 {
        self.kind
    }
    /// Actual factory containing the attachment.
    pub fn factory(&self) -> &GeneratedBodyDeclarationV1 {
        &self.factory
    }
    /// Exact same private compiler member path.
    pub fn member_path(&self) -> &[String] {
        &self.member_path
    }
    /// Actual frozen attachment port.
    pub fn attachment(&self) -> &TargetHelperBindingV1 {
        self.attachment.get()
    }
    /// Actual bounded attachment call span.
    pub fn span(&self) -> &crate::semantic::request::ByteRange {
        &self.span
    }
}
/// Retained private registration and collection consumers; metadata grants no loan.
pub struct GeneratedPrivateHashEngineV1 {
    registration: GeneratedBodyAdapterV1,
    receiver: GeneratedBodyRepresentationV1,
    issuer: GeneratedBodyRepresentationV1,
    contribution: GeneratedBodyAdapterV1,
    registration_span: crate::semantic::request::ByteRange,
    consumers: Vec<GeneratedPrivateHashConsumerV1>,
}
impl GeneratedPrivateHashEngineV1 {
    /// Actual selected privateHash wrapper.
    pub fn registration(&self) -> &GeneratedBodyAdapterV1 {
        &self.registration
    }
    /// Original receiver representation.
    pub fn receiver(&self) -> &GeneratedBodyRepresentationV1 {
        &self.receiver
    }
    /// Original borrow-only hasher issuer/revision.
    pub fn issuer(&self) -> &GeneratedBodyRepresentationV1 {
        &self.issuer
    }
    /// Actual receiver-specific contribution port.
    pub fn contribution(&self) -> &GeneratedBodyAdapterV1 {
        &self.contribution
    }
    /// Actual privateHash registration call span.
    pub fn registration_span(&self) -> &crate::semantic::request::ByteRange {
        &self.registration_span
    }
    /// Complete actual collection edges, empty for an unused receiver.
    pub fn consumers(&self) -> &[GeneratedPrivateHashConsumerV1] {
        &self.consumers
    }
    pub(in crate::semantic::target_binding_plan) fn copy(
        input: &GeneratedPrivateHashEngineEmissionV1<'_>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let registration = GeneratedBodyAdapterV1::copy(input.registration, k)?;
        let receiver = GeneratedBodyRepresentationV1::copy(input.receiver, k)?;
        let issuer = GeneratedBodyRepresentationV1::copy(input.issuer, k)?;
        let contribution = GeneratedBodyAdapterV1::copy(input.contribution, k)?;
        let registration_span = k.copy(input.registration_span)?;
        let mut consumers = reserve(input.consumers.len(), k)?;
        for consumer in input.consumers {
            k.unit()?;
            let mut member_path = reserve(consumer.member_path.len(), k)?;
            for part in consumer.member_path {
                member_path.push(super::super::super::super::symbols::copy_text(part, k)?);
            }
            consumers.push(GeneratedPrivateHashConsumerV1 {
                collection: consumer.collection,
                kind: consumer.kind,
                factory: declaration(consumer.factory, k)?,
                member_path,
                attachment: Owned::copy(consumer.attachment, k)?,
                span: k.copy(consumer.span)?,
            });
        }
        Ok(Self {
            registration,
            receiver,
            issuer,
            contribution,
            registration_span,
            consumers,
        })
    }
}
