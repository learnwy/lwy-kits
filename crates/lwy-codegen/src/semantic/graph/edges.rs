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
        match self {
            Self::Record { fields, .. } => vec![fields],
            Self::Union { cases, .. } => cases.iter().map(|c| c.fields.as_slice()).collect(),
            _ => vec![],
        }
    }
}
