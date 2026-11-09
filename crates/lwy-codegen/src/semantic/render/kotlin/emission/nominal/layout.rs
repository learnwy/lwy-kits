//! Borrow the original graph fields; no copied or independently interpreted type graph.
use super::*;

pub(super) struct Layout<'a> {
    pub node: &'a TypeNode,
}
pub(super) struct Field<'a> {
    pub ty: TypeId,
    pub name: Option<&'a str>,
    pub visibility: Visibility,
}
impl<'a> Layout<'a> {
    pub fn new(node: &'a TypeNode) -> Result<Self, E> {
        match node.shape {
            TypeShape::Record { .. }
            | TypeShape::Enum { .. }
            | TypeShape::Union { .. }
            | TypeShape::Newtype { .. }
            | TypeShape::Tuple(_) => Ok(Self { node }),
            _ => Err(E::ProjectionMismatch),
        }
    }
    pub fn tuple(&self) -> bool {
        matches!(self.node.shape, TypeShape::Tuple(_))
    }
    pub fn sum(&self) -> bool {
        matches!(
            self.node.shape,
            TypeShape::Enum { .. } | TypeShape::Union { .. }
        )
    }
    pub fn cases(&self) -> usize {
        match &self.node.shape {
            TypeShape::Enum { cases, .. } => cases.len(),
            TypeShape::Union { cases, .. } => cases.len(),
            _ => 1,
        }
    }
    pub fn case_name(&self, case: usize) -> Option<&'a str> {
        match &self.node.shape {
            TypeShape::Enum { cases, .. } => cases.get(case).map(|c| c.name.as_str()),
            TypeShape::Union { cases, .. } => cases.get(case).map(|c| c.name.as_str()),
            _ => None,
        }
    }
    pub fn case_visibility(&self, case: usize, k: &mut Kernel<'_, '_>) -> Result<Visibility, E> {
        let visibility = match &self.node.shape {
            TypeShape::Enum { cases, .. } => cases[case].constructor_visibility,
            TypeShape::Union { cases, .. } => cases[case].constructor_visibility,
            TypeShape::Newtype { .. } => Visibility::Private,
            TypeShape::Record { fields, .. } => {
                let mut visibility = Visibility::Public;
                for field in fields {
                    k.unit()?;
                    if field.visibility == Visibility::Private {
                        visibility = Visibility::Private;
                    }
                }
                visibility
            }
            _ => Visibility::Public,
        };
        Ok(visibility)
    }
    pub fn fields(&self, case: usize) -> usize {
        match &self.node.shape {
            TypeShape::Record { fields, .. } => fields.len(),
            TypeShape::Union { cases, .. } => cases[case].fields.len(),
            TypeShape::Newtype { .. } => 1,
            TypeShape::Tuple(items) => items.len(),
            _ => 0,
        }
    }
    pub fn field(
        &self,
        case: usize,
        field: usize,
        nodes: &[TypeNode],
        k: &mut Kernel<'_, '_>,
    ) -> Result<Field<'a>, E> {
        let member = match &self.node.shape {
            TypeShape::Record { fields, .. } => Some(&fields[field]),
            TypeShape::Union { cases, .. } => Some(&cases[case].fields[field]),
            TypeShape::Newtype { underlying, .. } => {
                return Ok(Field {
                    ty: *underlying,
                    name: None,
                    visibility: Visibility::Private,
                });
            }
            TypeShape::Tuple(items) => {
                return Ok(Field {
                    ty: items[field],
                    name: None,
                    visibility: Visibility::Public,
                });
            }
            _ => None,
        }
        .ok_or(E::ProjectionMismatch)?;
        let mut ty = member.ty;
        if member.optional {
            let mut presence = None;
            for node in nodes {
                k.unit()?;
                if matches!(node.shape, TypeShape::Presence(child) if child == ty) {
                    presence = Some(node.id);
                    break;
                }
            }
            ty = presence.ok_or(E::MissingReference)?;
        }
        Ok(Field {
            ty,
            name: Some(&member.name),
            visibility: member.visibility,
        })
    }
}
