//! Direct constructor operands retain source fields instead of invented target references.
use crate::semantic::{graph::*, target_types::ValueOperationRoleV1};
use std::borrow::Cow;

/// Fixed source operands. Optional fields remain explicit so the later reference
/// resolver must find their real Presence instance rather than invent a TypeId.
pub(in crate::semantic::render::typescript) enum ConstructorArguments<'a> {
    Empty,
    Value(TypeId),
    Tuple(&'a [TypeId]),
    Fields(&'a [RenderedField]),
}

/// An available direct value constructor. Collection views, runtime resources,
/// callable code and opaque images are planned by their separate real ports.
pub(in crate::semantic::render::typescript) struct ConstructorPlan<'a> {
    pub node: &'a TypeNode,
    pub role: ValueOperationRoleV1,
    pub member: Option<&'a str>,
    pub arguments: ConstructorArguments<'a>,
    pub return_ownership: ReturnOwnership,
}
pub(in crate::semantic::render::typescript) struct OperationSource<'a> {
    pub node: &'a TypeNode,
    pub role: ValueOperationRoleV1,
    pub member: Option<Cow<'a, str>>,
}
pub(in crate::semantic::render::typescript) struct PlannedOperation<'a> {
    pub source: OperationSource<'a>,
    pub signature: super::super::actual_signature::ActualSignature,
}
