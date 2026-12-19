//! Fields and union cases retain their original reference domain and provenance.
use super::*;
use crate::semantic::target_resource::{ProjectedFieldV1, ProjectedUnionCaseV1};
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) struct Field<'a> {
    pub name: &'a str,
    pub wire_name: &'a str,
    pub ty: Reference<'a>,
    pub optional: bool,
    pub visibility: Visibility,
    pub origin: OriginId,
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) enum Fields<'a> {
    Graph(&'a [RenderedField]),
    Library(&'a [ProjectedFieldV1<TargetTypeRefV1>]),
    One(Field<'a>),
}
impl<'a> Fields<'a> {
    pub fn empty() -> Self {
        Self::Graph(&[])
    }
    pub fn iter(self) -> impl Iterator<Item = Field<'a>> {
        let (graph, library, one) = match self {
            Self::Graph(v) => (v, &[][..], None),
            Self::Library(v) => (&[][..], v, None),
            Self::One(v) => (&[][..], &[][..], Some(v)),
        };
        graph
            .iter()
            .map(|f| Field {
                name: &f.name,
                wire_name: &f.wire_name,
                ty: Reference::Graph(f.ty),
                optional: f.optional,
                visibility: f.visibility,
                origin: f.origin,
            })
            .chain(library.iter().map(|f| Field {
                name: &f.name,
                wire_name: &f.wire_name,
                ty: Reference::Supplied(&f.ty),
                optional: f.optional,
                visibility: f.visibility,
                origin: f.origin,
            }))
            .chain(one)
    }
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) struct Case<'a> {
    pub name: &'a str,
    pub tag: &'a str,
    pub fields: Fields<'a>,
    pub constructor_visibility: Visibility,
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) enum Cases<'a> {
    Graph(&'a [UnionCase]),
    Library(&'a [ProjectedUnionCaseV1<TargetTypeRefV1>]),
}
impl<'a> Cases<'a> {
    pub fn iter(self) -> impl Iterator<Item = Case<'a>> {
        let (graph, library) = match self {
            Self::Graph(v) => (v, &[][..]),
            Self::Library(v) => (&[][..], v),
        };
        graph
            .iter()
            .map(|c| Case {
                name: &c.name,
                tag: &c.tag,
                fields: Fields::Graph(&c.fields),
                constructor_visibility: c.constructor_visibility,
            })
            .chain(library.iter().map(|c| Case {
                name: &c.name,
                tag: &c.tag,
                fields: Fields::Library(&c.fields),
                constructor_visibility: c.constructor_visibility,
            }))
    }
}
