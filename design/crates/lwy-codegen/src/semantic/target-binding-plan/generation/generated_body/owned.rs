//! Each recursive DTO retains the existing reader's pre-reserved iterative cleanup.
use super::super::super::{TargetBindingReadErrorV1 as E, owner::Owned};
use super::*;
use crate::semantic::target_resource::wire::closed_wire::*;
use crate::semantic::{graph::*, target_resource::*, target_types::*};
pub(in crate::semantic::target_binding_plan) mod values;
mod private_hash;
pub use private_hash::{GeneratedPrivateHashConsumerV1, GeneratedPrivateHashEngineV1};
use values::*;

/// Accepted immutable representation association; metadata does not mint a value owner.
pub struct GeneratedBodyRepresentationV1 {
    value: Value,
    revision: Revision,
    binding: Owned<TargetHelperBindingV1>,
}
impl GeneratedBodyRepresentationV1 {
    /// Exact original typed value, retaining control variants.
    pub fn value(&self) -> GeneratedBodyValueV1<'_> {
        self.value.view()
    }
    /// Actual selected representation revision.
    pub fn revision(&self) -> &Revision {
        &self.revision
    }
    /// Actual selected public value-owner binding.
    pub fn binding(&self) -> &TargetHelperBindingV1 {
        self.binding.get()
    }
    fn copy(
        input: GeneratedBodyRepresentationInputV1<'_>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        k.unit()?;
        Ok(Self {
            value: Value::copy(input.value, k)?,
            revision: k.copy(input.revision)?,
            binding: Owned::copy(input.binding, k)?,
        })
    }
}

/// Accepted public wrapper/helper association, distinct from the emitted implementation.
pub struct GeneratedBodyAdapterV1 {
    binding: Owned<TargetHelperBindingV1>,
    signature: Signature,
    representations: Vec<GeneratedBodyRepresentationV1>,
}
impl GeneratedBodyAdapterV1 {
    /// Exact public package/export/declaration/ABI selection.
    pub fn binding(&self) -> &TargetHelperBindingV1 {
        self.binding.get()
    }
    /// Exact typed compiler/port signature.
    pub fn signature(&self) -> GeneratedBodySignatureV1<'_> {
        self.signature.view()
    }
    /// Ordered typed argument and result representation associations.
    pub fn representations(&self) -> &[GeneratedBodyRepresentationV1] {
        &self.representations
    }
    fn copy(input: GeneratedBodyAdapterInputV1<'_>, k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        k.unit()?;
        let binding = Owned::copy(input.binding, k)?;
        let signature = Signature::copy(input.signature, k)?;
        let mut representations = reserve(input.representations.len(), k)?;
        for input in input.representations {
            representations.push(GeneratedBodyRepresentationV1::copy(*input, k)?);
        }
        Ok(Self {
            binding,
            signature,
            representations,
        })
    }
}

/// Finally admitted in-memory factory/body link; it is not a loader or Source proof.
pub struct GeneratedBodyEntryLinkV1 {
    entry: Entry,
    signature: Signature,
    implementation: GeneratedBodyDeclarationV1,
    member_path: Vec<String>,
    wrapper: GeneratedBodyAdapterV1,
    helpers: Vec<GeneratedBodyAdapterV1>,
    control: Option<Owned<super::super::super::BindingControlPlanV1>>,
    private_hash: Option<GeneratedPrivateHashEngineV1>,
}
impl GeneratedBodyEntryLinkV1 {
    /// Existing canonical operation identity and role.
    pub fn entry(&self) -> GeneratedBodyEntryV1<'_> {
        self.entry.view()
    }
    /// Existing exact compiler signature.
    pub fn signature(&self) -> GeneratedBodySignatureV1<'_> {
        self.signature.view()
    }
    /// Actual emitted implementation, distinct from the factory and wrapper.
    pub fn implementation(&self) -> &GeneratedBodyDeclarationV1 {
        &self.implementation
    }
    /// Fixed registered member path; these identifiers are never interpreted as code.
    pub fn member_path(&self) -> &[String] {
        &self.member_path
    }
    /// Independently approved actual compiler-wrapper association.
    pub fn wrapper(&self) -> &GeneratedBodyAdapterV1 {
        &self.wrapper
    }
    /// Complete actual selected helper-port associations.
    pub fn helpers(&self) -> &[GeneratedBodyAdapterV1] {
        &self.helpers
    }
    /// Exact existing frame/channel/control association.
    pub fn control(&self) -> Option<&super::super::super::BindingControlPlanV1> {
        self.control.as_ref().map(Owned::get)
    }
    /// Retained actual private registration and engine edges, never execution authority.
    pub fn private_hash(&self) -> Option<&GeneratedPrivateHashEngineV1> {
        self.private_hash.as_ref()
    }
    fn copy(input: &GeneratedBodyEntryLinkInputV1<'_>, k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        k.unit()?;
        let entry = Entry::copy(input.entry, k)?;
        let signature = Signature::copy(input.signature, k)?;
        let wrapper = GeneratedBodyAdapterV1::copy(input.wrapper, k)?;
        let control = match input.control {
            Some(value) => Some(Owned::copy(value, k)?),
            None => None,
        };
        let mut helpers = reserve(input.helpers.len(), k)?;
        for input in input.helpers {
            helpers.push(GeneratedBodyAdapterV1::copy(*input, k)?);
        }
        let mut member_path = reserve(input.member_path.len(), k)?;
        for part in input.member_path {
            member_path.push(super::super::super::symbols::copy_text(part, k)?);
        }
        Ok(Self {
            private_hash: input
                .private_hash
                .map(|value| GeneratedPrivateHashEngineV1::copy(value, k))
                .transpose()?,
            implementation: declaration(input.implementation, k)?,
            member_path,
            entry,
            signature,
            wrapper,
            helpers,
            control,
        })
    }
}
/// Finally admitted factory module and its complete finite entry set, never executable authority.
pub struct GeneratedBodyLinkV1 {
    binding: TargetRequestBindingV1,
    profile: ProfileId,
    contract: Revision,
    capability: GeneratedFactoryLinkCapabilityV1,
    factory: GeneratedBodyDeclarationV1,
    entries: Vec<GeneratedBodyEntryLinkV1>,
}
impl GeneratedBodyLinkV1 {
    /// Exact originating request binding.
    pub fn binding(&self) -> &TargetRequestBindingV1 {
        &self.binding
    }
    /// Actual selected profile.
    pub fn profile(&self) -> &ProfileId {
        &self.profile
    }
    /// Actual selected linking contract.
    pub fn contract(&self) -> &Revision {
        &self.contract
    }
    /// Required actual selected factory-link capability.
    pub fn capability(&self) -> &GeneratedFactoryLinkCapabilityV1 {
        &self.capability
    }
    /// Actual public factory export and its artifact association.
    pub fn factory(&self) -> &GeneratedBodyDeclarationV1 {
        &self.factory
    }
    /// Complete ordered entry links, including an honest empty factory module.
    pub fn entries(&self) -> &[GeneratedBodyEntryLinkV1] {
        &self.entries
    }
    pub(in crate::semantic::target_binding_plan) fn copy(
        input: &GeneratedBodyLinkInputV1<'_>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        let mut entries = reserve(input.entries.len(), k)?;
        for entry in input.entries {
            entries.push(GeneratedBodyEntryLinkV1::copy(entry, k)?);
        }
        Ok(Self {
            binding: k.copy(input.binding)?,
            profile: k.copy(input.profile)?,
            contract: k.copy(input.contract)?,
            capability: GeneratedFactoryLinkCapabilityV1 {
                contract: k.copy(&input.capability.contract)?,
            },
            factory: declaration(input.factory, k)?,
            entries,
        })
    }
}
pub(in crate::semantic::target_binding_plan) fn reserve<T>(
    count: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<T>, E> {
    k.admit_items(count as u64)
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    let mut values = Vec::new();
    values
        .try_reserve_exact(count)
        .map_err(|_| TargetResourceReadErrorV1::Limit)?;
    Ok(values)
}
pub(in crate::semantic::target_binding_plan) fn declaration(
    input: &GeneratedBodyDeclarationV1,
    k: &mut Kernel<'_, '_>,
) -> Result<GeneratedBodyDeclarationV1, E> {
    Ok(GeneratedBodyDeclarationV1 {
        target: k.copy(&input.target)?,
        emitted: k.copy(&input.emitted)?,
        span: k.copy(&input.span)?,
        origin: input.origin,
        visibility: input.visibility,
        kind: input.kind,
    })
}
