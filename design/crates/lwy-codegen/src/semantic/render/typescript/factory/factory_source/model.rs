//! Real registered leaf factories. Every body calls its own scope-resolved port.
use super::super::super::text::TypeScriptTokenV1;
use super::super::super::{
    actual_role::*,
    family_source::{FamilyInput, LeafPort},
    role_text::{RuntimeNames, TypeName},
};
use super::syntax::rejected;
use crate::semantic::{
    codec_plan::CodecIdentity,
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    request::{ByteRange, GeneratedMapping},
    symbol::*,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
/// A selected output placement is distinct from both its APP wrapper and port.
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) struct LeafFactoryEntry<'a, 'f> {
    pub basis: FactoryEntryBasis<'a, 'f>,
    pub implementation: &'a TargetSymbol,
    pub member: &'a str,
    pub origin: OriginId,
    pub port: LeafPort,
    pub adapters: EmittedPorts<'f>,
}
/// Actual public selections used for this body, separate from expected links.
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) enum EmittedPorts<'a> {
    Direct {
        wrapper: GeneratedBodyAdapterInputV1<'a>,
        helpers: &'a [GeneratedBodyAdapterInputV1<'a>],
    },
    V2 {
        wrapper: GeneratedBodyAdapterInputV2<'a>,
        helpers: &'a [GeneratedBodyAdapterInputV2<'a>],
    },
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) struct DirectEmittedPorts<'a> {
    pub wrapper: GeneratedBodyAdapterInputV1<'a>,
    pub helpers: &'a [GeneratedBodyAdapterInputV1<'a>],
}
impl<'a> EmittedPorts<'a> {
    pub(in crate::semantic::render::typescript) fn len(self) -> usize {
        match self {
            Self::Direct { helpers, .. } => helpers.len(),
            Self::V2 { helpers, .. } => helpers.len(),
        }
    }
    pub(in crate::semantic::render::typescript) fn direct_wrapper(
        self,
    ) -> Result<GeneratedBodyAdapterInputV1<'a>, SourceTypeRenderErrorV1> {
        match self {
            Self::Direct { wrapper, .. }
            | Self::V2 {
                wrapper: GeneratedBodyAdapterInputV2::DirectV1(wrapper),
                ..
            } => Ok(wrapper),
            _ => Err(SourceTypeRenderErrorV1::Rejected(rejected(
                E::HelperMismatch,
            ))),
        }
    }
    pub(in crate::semantic::render::typescript) fn direct_helper(
        self,
    ) -> Result<GeneratedBodyAdapterInputV1<'a>, SourceTypeRenderErrorV1> {
        match self {
            Self::Direct {
                helpers: [helper], ..
            }
            | Self::V2 {
                helpers: [GeneratedBodyAdapterInputV2::DirectV1(helper)],
                ..
            } => Ok(*helper),
            _ => Err(SourceTypeRenderErrorV1::Rejected(rejected(
                E::HelperMismatch,
            ))),
        }
    }
    pub(in crate::semantic::render::typescript) fn signature(
        self,
    ) -> Result<GeneratedBodySignatureV1<'a>, SourceTypeRenderErrorV1> {
        match self {
            Self::Direct {
                helpers: [helper], ..
            } => Ok(helper.signature),
            Self::V2 {
                helpers: [GeneratedBodyAdapterInputV2::DirectV1(helper)],
                ..
            } => Ok(helper.signature),
            Self::V2 {
                helpers: [GeneratedBodyAdapterInputV2::CodecV1(helper)],
                ..
            } => Ok(GeneratedBodySignatureV1::TypeOperation(&helper.signature)),
            _ => Err(SourceTypeRenderErrorV1::Rejected(rejected(
                E::HelperMismatch,
            ))),
        }
    }
    pub(in crate::semantic::render::typescript) fn direct(
        self,
    ) -> Result<DirectEmittedPorts<'a>, SourceTypeRenderErrorV1> {
        match self {
            Self::Direct { wrapper, helpers } => Ok(DirectEmittedPorts { wrapper, helpers }),
            Self::V2 { .. } => Err(SourceTypeRenderErrorV1::Rejected(rejected(
                E::HelperMismatch,
            ))),
        }
    }
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) enum FactoryEntryBasis<'a, 'f> {
    Binding {
        operation: &'f BindingOperationInputV1<'f>,
        compiler: &'a BindingRoleV1,
    },
    TypeOperation(&'a TypeOperationV1),
    CodecOperation(&'a TypeOperationV1, &'f CodecIdentity),
}
impl FactoryEntryBasis<'_, '_> {
    pub(in crate::semantic::render::typescript) fn visibility(&self) -> TargetVisibilityV1 {
        match self {
            Self::Binding { operation, .. } => operation.visibility,
            Self::TypeOperation(operation) => operation.visibility,
            Self::CodecOperation(operation, _) => operation.visibility,
        }
    }
}
pub(in crate::semantic::render::typescript) enum ActualFactorySignature<'a> {
    Binding(&'a ActualRole),
    TypeOperation(&'a super::super::super::actual_signature::ActualSignature),
}
pub(in crate::semantic::render::typescript) enum ActualFactoryIdentity<'a> {
    Binding {
        leaf: &'a str,
        key: &'a ConcreteBindingKeyV1,
        role: BindingRoleKindV1,
    },
    TypeOperation {
        type_id: TypeId,
        role: ValueOperationRoleV1,
        member: Option<String>,
    },
    CodecOperation {
        type_id: TypeId,
        role: ValueOperationRoleV1,
        identity: &'a CodecIdentity,
    },
}
impl ActualFactoryIdentity<'_> {
    pub(in crate::semantic::render::typescript) fn read(&self) -> GeneratedBodyEntryV1<'_> {
        match self {
            Self::Binding { leaf, key, role } => GeneratedBodyEntryV1::Binding {
                leaf,
                key,
                role: *role,
            },
            Self::TypeOperation {
                type_id,
                role,
                member,
            } => GeneratedBodyEntryV1::TypeOperation {
                type_id: *type_id,
                role: *role,
                member: member.as_deref(),
            },
            Self::CodecOperation {
                type_id,
                role,
                identity,
            } => GeneratedBodyEntryV1::CodecOperation {
                type_id: *type_id,
                role: *role,
                identity,
            },
        }
    }
}
pub(in crate::semantic::render::typescript) struct FactoryImports<'a> {
    pub runtime: &'a NativePackageRef,
    pub values: &'a NativePackageRef,
    pub standard: &'a NativePackageRef,
    pub runtime_namespace: &'a str,
    pub values_namespace: &'a str,
    pub standard_namespace: &'a str,
    pub names: RuntimeNames<'a>,
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) struct FactoryInput<'a, 'f> {
    /// Original frozen native port selections for actual private collection attachments.
    pub native_options: Option<&'f TargetRenderOptionsV1>,
    pub export: &'a TargetSymbol,
    pub path: &'a String,
    pub profile_name: &'a str,
    pub entries_name: &'a str,
    pub entries: &'a [LeafFactoryEntry<'a, 'f>],
    pub types: &'a [TypeName<'a>],
    pub imports: &'a FactoryImports<'a>,
    pub families: &'a FamilyInput<'a>,
    pub native_members: &'a [super::super::super::native_members::NativeMemberPlan<'a>],
    /// Type declarations/imports produced by the same typed module planner.
    pub type_source: &'a [TypeScriptTokenV1<'a>],
    /// Actual prepared support definitions for library result references.
    pub prepared_types: Option<&'a crate::semantic::target_resource::PreparedTargetTypeViewV1>,
    /// Shared nominal declarations and original binder-owned families.
    pub shared_types: Option<SharedFactoryTypes<'a>>,
    /// Later fragments in the same module reuse the first fragment's imports.
    pub omit_imports: bool,
    pub origin: OriginId,
    /// Actual selected backend registration ABI. This is an emitter input,
    /// separate from the independent factory requirement checked after emission.
    pub registration_contract: &'a Revision,
}
pub(in crate::semantic::render::typescript) struct ActualFactoryEntry<'a> {
    pub identity: ActualFactoryIdentity<'a>,
    pub(in crate::semantic::render::typescript::factory::factory_source) signature:
        crate::semantic::render::typescript::factory::factory_source::checks::signatures::SignatureIndex,
    pub compiler_symbol: EmittedSymbol,
    pub compiler_span: ByteRange,
    pub implementation: GeneratedBodyDeclarationV1,
    pub member_path: Vec<String>,
    pub adapters: EmittedPorts<'a>,
    pub private_hash: Option<ActualPrivateHash<'a>>,
    pub codec_calls: Vec<crate::semantic::target_resource::CodecRuntimeCallSiteV1>,
}
pub(in crate::semantic::render::typescript) struct ActualPrivateHash<'a> {
    pub registration: GeneratedBodyAdapterInputV1<'a>,
    pub receiver: GeneratedBodyRepresentationInputV1<'a>,
    pub issuer: GeneratedBodyRepresentationInputV1<'a>,
    pub contribution: GeneratedBodyAdapterInputV1<'a>,
    pub registration_span: ByteRange,
    pub consumers: Vec<ActualPrivateHashConsumer<'a>>,
}
pub(in crate::semantic::render::typescript) struct ActualPrivateHashConsumer<'a> {
    pub collection: TypeId,
    pub kind: GeneratedPrivateHashConsumerKindV1,
    pub attachment: &'a TargetHelperBindingV1,
    pub span: ByteRange,
}
pub(in crate::semantic::render::typescript) struct ActualFactory<'a> {
    pub private_hash_calls: Vec<GeneratedPrivateHashCallV1<'a>>,
    pub codec_import: Option<ByteRange>,
    pub file: ArtifactFile,
    pub declaration: GeneratedBodyDeclarationV1,
    pub entries: Vec<ActualFactoryEntry<'a>>,
    pub(in crate::semantic::render::typescript::factory::factory_source) signatures:
        crate::semantic::render::typescript::factory::factory_source::checks::signatures::Signatures,
    pub mappings: Vec<GeneratedMapping>,
    #[cfg(test)]
    pub symbols: Vec<TypeSymbol>,
    pub bindings: Vec<crate::semantic::target_resource::SymbolBindingV1>,
    pub registration_contract: Revision,
}
impl ActualFactory<'_> {
    pub(in crate::semantic::render::typescript) fn signature(
        &self,
        entry: &ActualFactoryEntry<'_>,
    ) -> ActualFactorySignature<'_> {
        self.signatures.view(entry.signature)
    }

    pub(in crate::semantic::render::typescript) fn binding_records<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<BindingArtifactInputV1<'s>>, SourceTypeRenderErrorV1> {
        owner.admit_items(self.entries.len() as u64)?;
        let mut records = Vec::new();
        if records.try_reserve_exact(self.entries.len()).is_err() {
            return owner.reject(rejected(E::Limit));
        }
        for entry in &self.entries {
            owner.unit()?;
            let ActualFactorySignature::Binding(actual) = self.signature(entry) else {
                continue;
            };
            let role = actual.declaration();
            records.push(BindingArtifactInputV1 {
                package: &role.target.package,
                declaration: BindingArtifactDeclarationV1::Role(role),
                symbol: &entry.compiler_symbol,
                declaration_start: entry.compiler_span.start,
                declaration_end: entry.compiler_span.end,
                origin: entry.implementation.origin,
            });
        }
        Ok(records)
    }
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) struct SharedFactoryTypes<'a> {
    pub module: &'a str,
    pub owners: &'a str,
}
