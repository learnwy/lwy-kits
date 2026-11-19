//! Complete plan, total dispositions and concrete syntax-helper body.
use super::super::*;
use crate::semantic::{
    graph::*, request::*, target_resource::TargetRequestBindingV1, target_types::*,
};
/// Why a catalogue identity supplies no operation instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityReasonV1 {
    /// Type declaration.
    Type,
    /// Static constraint.
    Constraint,
    /// Schema definition.
    Schema,
    /// Syntax with no accepted finite rule.
    Syntax,
    /// Foreign boundary definition.
    Boundary,
    /// Static rule.
    StaticRule,
    /// Constant data.
    Constant,
}
/// Actual declaration-backed finite operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationFiniteKindV1 {
    /// Private Slot request.
    SlotRequest,
    /// Private Slot cancel.
    SlotCancel,
}
/// Total classification; source signatures remain exclusive to declarations.
// Remove when a compatible compact or approved versioned row preserves Wire, minor,
// checked A77 facts, original Work, borrowed reads and fallible cleanup.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The inline public A77 template preserves the existing guarded row ownership."
)]
pub enum LeafDispositionKindV1 {
    /// No concrete operation may select this row.
    IdentityOnly(IdentityReasonV1),
    /// Actual source declaration and template.
    CallableTemplate {
        /// Exact declaration.
        declaration: RenderSymbolId,
        /// Source signature.
        signature: DeclSignature,
    },
    /// Actual finite source declaration.
    FiniteDeclarationTemplate {
        /// Exact declaration.
        declaration: RenderSymbolId,
        /// Source signature.
        signature: DeclSignature,
        /// Exact finite relation.
        kind: DeclarationFiniteKindV1,
    },
    /// Distinct catalogue declaration and checked intrinsic implementations (A77).
    AssociatedDeclarationTemplate {
        /// Exact independently accepted A77 revision.
        association_contract: Revision,
        /// Actual catalogue-facing declaration, never aliased to an intrinsic.
        public: BindingSourceTemplateV1,
        /// Existing finite rule, or ordinary semantics.
        finite: Option<DeclarationFiniteKindV1>,
        /// Distinct implementations in canonical full-symbol Wire order.
        implementations: Vec<BindingImplementationAssociationV1>,
    },
    /// Signature-free syntax with precisely its admitted rules.
    SyntaxTemplate {
        /// Admitted resource basis.
        basis: SyntaxBasisV1,
        /// Ordered allowed rules.
        rules: Vec<SyntaxRuleV1>,
    },
}
/// One row of the complete admitted catalogue index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeafDispositionV1 {
    /// Canonical leaf.
    pub leaf: String,
    /// Actual source anchor.
    pub source: BuiltinSourceRef,
    /// Exact operation laws.
    pub semantics: Revision,
    /// Checked classification.
    pub disposition: LeafDispositionKindV1,
    /// Unchanged source requirements.
    pub requirements: Vec<HelperRequirement>,
    /// Request-local provenance, never key material.
    pub origin: OriginId,
}
/// Declaration templates and checked syntax facts are different sources.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "The accepted neutral DTO owns complete signature fields directly; the Wire owner meters allocation and disposes recursive values iteratively."
)]
pub enum SignatureBasisV1 {
    /// Genuine declaration signature.
    DeclarationSignature(DeclSignature),
    /// Genuine checked expression facts retained by LOWER.
    CheckedSyntax,
}
/// One complete selected concrete instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingInstanceV1 {
    /// Canonical leaf.
    pub leaf: String,
    /// Complete concrete semantic identity.
    pub key: ConcreteBindingKeyV1,
    /// Source of the logical signature.
    pub signature_basis: SignatureBasisV1,
    /// Concrete checked signature before identity-only parameter renaming.
    pub normalized_signature: DeclSignature,
    /// Exact checked access.
    pub visibility: TargetVisibilityV1,
    /// Qualified implementation convention.
    pub convention: TargetConventionV1,
    /// Actual selected helper and primary target entry.
    pub selection: TargetHelperBindingV1,
    /// Complete ordered adapter roles.
    pub roles: Vec<BindingRoleV1>,
    /// Exactly absent for immediate leaf calls.
    pub control: Option<BindingControlPlanV1>,
    /// Complete helper closure including the selected helper.
    pub requirements: Vec<HelperRequirement>,
    /// Sorted unique original uses.
    pub origins: Vec<OriginId>,
}
/// Complete non-authoritative sibling product; no embedded self digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetBindingPlanV1 {
    /// Must be lwy.target-binding-plan.
    pub schema: String,
    /// Must be one.
    pub major: u32,
    /// One exactly for a checked associated-declaration index; otherwise zero.
    pub minor: u32,
    /// Exact independently accepted target-binding revision.
    pub contract: Revision,
    /// Exact originating request agreement.
    pub binding: TargetRequestBindingV1,
    /// Actual admitted source package.
    pub library: PackageInstanceId,
    /// Actual complete admitted bundle identity.
    pub bundle_content: Digest,
    /// Total index, sorted by leaf bytes.
    pub index: Vec<LeafDispositionV1>,
    /// Complete selected instances, sorted by leaf and canonical key bytes.
    pub instances: Vec<BindingInstanceV1>,
}
/// Revision-bearing concrete syntax helper artifact; excludes its own revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiniteHelperBodyV1 {
    /// Must be lwy.finite-syntax-helper.
    pub schema: String,
    /// Must be one.
    pub major: u32,
    /// Must be zero.
    pub minor: u32,
    /// Accepted projection law.
    pub contract: Revision,
    /// Exact syntax leaf.
    pub leaf: String,
    /// Actual finite semantic key.
    pub key: ConcreteBindingKeyV1,
    /// Real selected pre-emission public entry.
    pub public_entry: String,
    /// Exact concrete logical signature.
    pub signature: DeclSignature,
    /// Must equal syntax basis semantics.
    pub algorithm_revision: Revision,
    /// Complete selected immutable data closure.
    pub data_revisions: Vec<Revision>,
    /// Complete actual dependencies, excluding this generated helper.
    pub transitive: Vec<HelperRequirement>,
}
