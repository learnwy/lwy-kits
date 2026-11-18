//! Closed physical port facts, separate from emitted names and source authority.
/// Closed SDK port selected independently of emitted names or Source authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CppValuePortV1 {
    /// Clone an ordinary stored root.
    Clone,
    /// Retire an ordinary stored root.
    Release,
    /// Compare stored values for equality through their original owner.
    Equal,
    /// Compare stored values through the original ordering protocol.
    Compare,
    /// Construct the inhabited Unit value.
    MakeUnit,
    /// Construct a stored Bool from its checked scalar carrier.
    MakeBool,
    /// Construct a supported nonnumeric scalar leaf.
    MakeLeaf,
    /// Construct a stored numeric scalar through the numeric owner.
    MakeNumeric,
    /// Construct a validated fixed-integer Range.
    MakeRange,
    /// Construct an aggregate from its original ordered arguments.
    Construct {
        /// Number of logical arguments in the selected operation.
        arguments: usize,
    },
    /// Construct a selected case with its original ordered payload arguments.
    ConstructCase {
        /// Number of logical payload arguments in the selected operation.
        arguments: usize,
    },
    /// Project the selected stored child.
    Project,
    /// Match the original stored case and borrow its payload view.
    Match,
    /// Update an immutable aggregate through the original value owner.
    Update,
    /// Construct an ordered homogeneous sequence.
    Sequence,
    /// Construct a Map with its original Key and seed.
    Map,
    /// Construct a Set with its original Key and seed.
    Set,
    /// Invoke a genuine prepared synchronous Source entry.
    CompiledCode,
}
/// Original graph planning chooses a port before the writer or any byte span exists.
pub(in crate::semantic::render::cpp) fn planned(
    op: &crate::semantic::render::cpp::graph::graph_operations::Op,
) -> CppValuePortV1 {
    use crate::semantic::graph::ScalarKind as S;
    use crate::semantic::render::cpp::graph::graph_model::OperationBody as B;
    use CppValuePortV1 as P;
    match &op.body {
        B::Clone => P::Clone,
        B::Release => P::Release,
        B::Equal => P::Equal,
        B::Compare => P::Compare,
        B::CodeCall => P::CompiledCode,
        B::Range { .. } => P::MakeRange,
        B::Literal(s) => match s {
            S::Unit => P::MakeUnit,
            S::Bool => P::MakeBool,
            n if crate::semantic::render::cpp::graph::graph_model::numeric(*n).is_some() => {
                P::MakeNumeric
            }
            _ => P::MakeLeaf,
        },
        B::Make {
            payload: Some(_), ..
        } => P::ConstructCase {
            arguments: op.parameters.len(),
        },
        B::Make { payload: None, .. } => P::Construct {
            arguments: op.parameters.len(),
        },
        B::Project { .. } => P::Project,
        B::Match { .. } => P::Match,
        B::Update { .. } => P::Update,
        B::Sequence => P::Sequence,
        B::Map => P::Map,
        B::Set => P::Set,
    }
}
