//! Structural edges shared by validation and codec planning.
use super::{ConcreteTypeIdentity, RenderedField, TypeId, TypeShape};
impl TypeShape {
    /// Every graph reference, including specialization identity arguments.
    pub fn references(&self) -> Vec<TypeId> {
        use TypeShape::*;
        let mut refs = match self {
            Scalar(_) | Resource(_) => vec![],
            Tuple(xs) => xs.clone(),
            Array { element, .. }
            | List(element)
            | Set(element)
            | Option(element)
            | Nullable(element)
            | Presence(element)
            | Range(element) => vec![*element],
            Map { key, value } => vec![*key, *value],
            Result { ok, error } => vec![*ok, *error],
            Outcome { success, error } | Task { success, error } => vec![*success, *error],
            Stream { element, error } => vec![*element, *error],
            Callable(call) => call
                .parameters
                .iter()
                .map(|p| p.ty)
                .chain([call.returns])
                .collect(),
            Record { fields, .. } => fields.iter().map(|f| f.ty).collect(),
            Enum { .. } => vec![],
            Union { cases, .. } => cases
                .iter()
                .flat_map(|c| c.fields.iter().map(|f| f.ty))
                .collect(),
            Newtype { underlying, .. } => vec![*underlying],
            RuntimeToken { resource, .. } => resource.iter().copied().collect(),
            Codec { value, .. } => vec![*value],
            LibraryOpaque { arguments, .. } => arguments.clone(),
        };
        if let Some(identity) = self.identity() {
            refs.extend(&identity.type_arguments);
        }
        refs
    }
    /// Stored value children, excluding phantom specialization identity arguments.
    pub fn payload_references(&self) -> Vec<TypeId> {
        match self {
            Self::Record { fields, .. } => fields.iter().map(|f| f.ty).collect(),
            Self::Union { cases, .. } => cases
                .iter()
                .flat_map(|c| c.fields.iter().map(|f| f.ty))
                .collect(),
            Self::Newtype { underlying, .. } => vec![*underlying],
            Self::Enum { .. } => vec![],
            _ => self.references(),
        }
    }
    /// Nominal identity, when this shape has one.
    pub fn identity(&self) -> Option<&ConcreteTypeIdentity> {
        match self {
            Self::Record { identity, .. }
            | Self::Enum { identity, .. }
            | Self::Union { identity, .. }
            | Self::Newtype { identity, .. }
            | Self::LibraryOpaque { identity, .. } => Some(identity),
            _ => None,
        }
    }
    /// Payload field groups; union cases have separate field namespaces.
    pub fn field_groups(&self) -> Vec<&[RenderedField]> {
        self.field_groups_iter().collect()
    }
    /// Borrow field groups without materializing a list of union case payloads.
    pub fn field_groups_iter(&self) -> impl Iterator<Item = &[RenderedField]> {
        let (record, cases): (Option<&[RenderedField]>, &[super::UnionCase]) = match self {
            Self::Record { fields, .. } => (Some(fields), &[]),
            Self::Union { cases, .. } => (None, cases),
            _ => (None, &[]),
        };
        record
            .into_iter()
            .chain(cases.iter().map(|case| case.fields.as_slice()))
    }
    // Union case metadata must be admitted before counting its nested field edges.
    pub(crate) fn reference_groups_len(&self) -> usize {
        match self {
            Self::Union { cases, .. } => cases.len(),
            _ => 0,
        }
    }
    pub(crate) fn reference_count(&self) -> Option<usize> {
        use TypeShape::*;
        let payload = match self {
            Scalar(_) | Resource(_) | Enum { .. } => 0,
            Tuple(elements) => elements.len(),
            Map { .. } | Result { .. } | Outcome { .. } | Task { .. } | Stream { .. } => 2,
            Callable(call) => call.parameters.len().checked_add(1)?,
            Record { fields, .. } => fields.len(),
            Union { cases, .. } => cases
                .iter()
                .try_fold(0usize, |sum, case| sum.checked_add(case.fields.len()))?,
            RuntimeToken { resource, .. } => usize::from(resource.is_some()),
            LibraryOpaque { arguments, .. } => arguments.len(),
            Array { .. }
            | List(_)
            | Set(_)
            | Option(_)
            | Nullable(_)
            | Presence(_)
            | Range(_)
            | Newtype { .. }
            | Codec { .. } => 1,
        };
        payload.checked_add(
            self.identity()
                .map_or(0, |identity| identity.type_arguments.len()),
        )
    }
    pub(crate) fn payload_reference_count(&self) -> Option<usize> {
        match self {
            Self::Record { fields, .. } => Some(fields.len()),
            Self::Union { cases, .. } => cases
                .iter()
                .try_fold(0usize, |sum, case| sum.checked_add(case.fields.len())),
            Self::Newtype { .. } => Some(1),
            Self::Enum { .. } => Some(0),
            _ => self.reference_count(),
        }
    }
}
