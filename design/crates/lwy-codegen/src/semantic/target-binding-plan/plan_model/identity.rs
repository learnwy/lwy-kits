//! Semantic identity excludes all request-local allocation and origin IDs.
use super::super::FormatIdentityV1;
use crate::semantic::{graph::*, request::*};
/// Exact syntax resource location and bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceResourceRefV1 {
    /// Confined library-relative path.
    pub path: String,
    /// Actual source-resource digest.
    pub content: Digest,
}
/// Catalogue syntax anchor, distinct from a checked expression's node kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyntaxSourceRefV1 {
    /// Actual catalogue production.
    Syntax {
        /// Production identifier.
        production: String,
    },
}
/// Existing bundle source-reference union, projected without importing LANG.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuiltinSourceRef {
    /// Actual source declaration.
    Symbol(RenderSymbolId),
    /// Actual syntax production.
    Syntax {
        /// Production identifier.
        production: String,
    },
    /// Actual boundary schema field.
    Boundary {
        /// Resource path.
        schema: String,
        /// Field path.
        field: String,
    },
}
/// Exact admitted basis for finite syntax projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxBasisV1 {
    /// Actual source package.
    pub library: PackageInstanceId,
    /// Catalogue syntax anchor.
    pub source: SyntaxSourceRefV1,
    /// Source operation laws.
    pub semantics: Revision,
    /// Actual grammar bytes.
    pub grammar: SourceResourceRefV1,
    /// Format's intrinsic-rule bytes; absent for Array and tuples.
    pub intrinsic_rules: Option<SourceResourceRefV1>,
    /// Accepted target-binding contract revision.
    pub projection: Revision,
}
/// The only accepted finite syntax rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxRuleV1 {
    /// Decoded checked interpolation.
    FormatInterpolate,
    /// Fixed-length Array operands.
    ArrayConstruct,
    /// Ordered tuple operands, including Unit.
    TupleConstruct,
    /// Checked constant tuple member.
    TupleProject,
}
/// Declaration and syntax identities never substitute for each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperationIdentityV1 {
    /// Actual source declaration, including overload occurrence.
    Declaration(RenderSymbolId),
    /// Admitted rule plus actual source-resource basis.
    SyntaxFinite {
        /// Exact admitted basis.
        basis: SyntaxBasisV1,
        /// Closed rule.
        rule: SyntaxRuleV1,
    },
}
/// Finite call semantics retained in the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FiniteCallV1 {
    /// Ordinary declaration operation.
    Ordinary,
    /// Tuple construction.
    TupleConstruct,
    /// Constant tuple member.
    TupleProject(u32),
    /// Fixed-length Array construction.
    ArrayConstruct,
    /// Complete decoded interpolation semantics.
    Format(FormatIdentityV1),
    /// Exact private Slot request declaration.
    SlotRequest(RenderSymbolId),
    /// Exact private Slot cancellation declaration.
    SlotCancel(RenderSymbolId),
}
/// Fully concrete semantic operation key, encoded with the shared closed Wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConcreteBindingKeyV1 {
    /// Actual declaration or syntax identity.
    pub operation: OperationIdentityV1,
    /// Full formal-order type, length and profile arguments.
    pub arguments: Vec<DeclArgument>,
    /// Concrete normalized logical signature.
    pub signature: DeclSignature,
    /// Exact finite semantics.
    pub finite_call: FiniteCallV1,
}
