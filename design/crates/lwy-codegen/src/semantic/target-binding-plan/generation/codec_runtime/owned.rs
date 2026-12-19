//! Accepted V2 metadata owns typed signatures and Codec associations with iterative cleanup.
use super::*;
use crate::semantic::target_binding_plan::{
    GeneratedBodyDeclarationV1, GeneratedBodyEntryV1, GeneratedBodySignatureV1,
    TargetBindingReadErrorV1 as E,
    generated_body::{
        GeneratedBodyLinkV1,
        owned::{
            self,
            values::{Entry, Signature},
        },
    },
    owner::Owned,
};
use crate::semantic::target_resource::{CodecRuntimeCallSiteV1, wire::closed_wire::*};

/// One finally admitted Codec entry; metadata does not mint a loaded callable.
pub struct GeneratedCodecBodyEntryV2 {
    entry: Entry,
    signature: Signature,
    factory: GeneratedBodyDeclarationV1,
    implementation: GeneratedBodyDeclarationV1,
    binding: Owned<CodecImplementationBindingV1>,
    member_path: Vec<String>,
    calls: Vec<CodecRuntimeCallSiteV1>,
}
impl GeneratedCodecBodyEntryV2 {
    /// Complete original canonical operation identity.
    pub fn entry(&self) -> GeneratedBodyEntryV1<'_> {
        self.entry.view()
    }
    /// Complete unchanged compiler signature.
    pub fn signature(&self) -> GeneratedBodySignatureV1<'_> {
        self.signature.view()
    }
    /// Actual emitted factory.
    pub fn factory(&self) -> &GeneratedBodyDeclarationV1 {
        &self.factory
    }
    /// Actual emitted implementation.
    pub fn implementation(&self) -> &GeneratedBodyDeclarationV1 {
        &self.implementation
    }
    /// Original selected source-to-runtime association.
    pub fn binding(&self) -> &CodecImplementationBindingV1 {
        self.binding.get()
    }
    /// Exact returned member path.
    pub fn member_path(&self) -> &[String] {
        &self.member_path
    }
    /// Actual typed emitter call records.
    pub fn calls(&self) -> &[CodecRuntimeCallSiteV1] {
        &self.calls
    }
    pub(in crate::semantic::target_binding_plan) fn copy(
        actual: &GeneratedBodyEmissionV2<'_>,
        binding: &CodecImplementationBindingV1,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let entry = Entry::copy(actual.entry, k)?;
        let signature = Signature::copy(actual.signature, k)?;
        let binding = Owned::copy(binding, k)?;
        k.admit_items(actual.member_path.len() as u64)?;
        let mut member_path = Vec::new();
        member_path
            .try_reserve_exact(actual.member_path.len())
            .map_err(|_| crate::semantic::target_resource::TargetResourceReadErrorV1::Limit)?;
        for part in actual.member_path {
            k.unit()?;
            member_path.push(k.copy(part)?);
        }
        k.admit_items(actual.codec_calls.len() as u64)?;
        let mut calls = Vec::new();
        calls
            .try_reserve_exact(actual.codec_calls.len())
            .map_err(|_| crate::semantic::target_resource::TargetResourceReadErrorV1::Limit)?;
        for call in actual.codec_calls {
            k.unit()?;
            calls.push(k.copy(call)?);
        }
        Ok(Self {
            entry,
            signature,
            binding,
            factory: owned::declaration(actual.factory, k)?,
            implementation: owned::declaration(actual.implementation, k)?,
            member_path,
            calls,
        })
    }
}
/// Complete admitted V2 association set, retaining genuine direct and Codec ports.
pub struct GeneratedBodyProofV2 {
    pub(in crate::semantic::target_binding_plan) direct: Vec<GeneratedBodyLinkV1>,
    pub(in crate::semantic::target_binding_plan) codecs: Vec<GeneratedCodecBodyEntryV2>,
    pub(in crate::semantic::target_binding_plan) abi: Owned<CodecRuntimeAbiV1>,
}
impl GeneratedBodyProofV2 {
    /// Admitted legacy direct associations with unchanged strict equality.
    pub fn direct_links(&self) -> &[GeneratedBodyLinkV1] {
        &self.direct
    }
    /// Complete admitted selected Codec entry associations.
    pub fn codec_entries(&self) -> &[GeneratedCodecBodyEntryV2] {
        &self.codecs
    }
    /// Independently selected ABI joined to these actual emitted records.
    pub fn codec_abi(&self) -> &CodecRuntimeAbiV1 {
        self.abi.get()
    }
}
