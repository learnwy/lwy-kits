//! Borrowed Graph/Library view. Local Library slots never become Graph TypeIds.
use super::text::Text;
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{
        SupportTypeDefinitionV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel,
    },
    target_types::TargetTypeRefV1,
};
mod shape;
mod fields;
mod aliases;
mod cycles;
pub(in crate::semantic::render::swift) use cycles::acyclic;
pub(in crate::semantic::render::swift) use fields::{Cases, Field, Fields};
pub(in crate::semantic::render::swift) use shape::{Identity, References, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::semantic::render::swift) enum Id {
    Graph(TypeId),
    Library(usize),
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) enum Reference<'a> {
    Graph(TypeId),
    Supplied(&'a TargetTypeRefV1),
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::swift) struct Node<'a> {
    pub id: Id,
    pub origin: OriginId,
    pub shape: Shape<'a>,
}
pub(in crate::semantic::render::swift) struct Model<'a> {
    pub request: &'a TypeEmissionRequest,
    pub support: &'a [SupportTypeDefinitionV1],
    aliases: Vec<Option<TypeId>>,
}
impl<'a> Model<'a> {
    pub fn new(
        request: &'a TypeEmissionRequest,
        support: &'a [SupportTypeDefinitionV1],
        k: &mut Kernel<'_, '_>,
    ) -> Result<Self, E> {
        k.admit_items(support.len() as u64)?;
        let mut aliases = Vec::new();
        aliases
            .try_reserve_exact(support.len())
            .map_err(|_| E::Limit)?;
        for _ in support {
            k.unit()?;
            aliases.push(None);
        }
        let mut model = Self {
            request,
            support,
            aliases,
        };
        aliases::resolve(&mut model, k)?;
        Ok(model)
    }
    pub fn len(&self) -> usize {
        self.request.graph.nodes.len() + self.support.len()
    }
    pub fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.request
            .graph
            .nodes
            .iter()
            .map(|n| Id::Graph(n.id))
            .chain((0..self.support.len()).map(Id::Library))
    }
    pub fn canonical(&self, id: Id) -> Id {
        match id {
            Id::Library(i) => self.aliases[i].map(Id::Graph).unwrap_or(id),
            _ => id,
        }
    }
    pub fn resolve(&self, reference: Reference<'_>, k: &mut Kernel<'_, '_>) -> Result<Id, E> {
        let raw = match reference {
            Reference::Graph(id) => Id::Graph(id),
            Reference::Supplied(TargetTypeRefV1::Graph(id)) => Id::Graph(*id),
            Reference::Supplied(reference) => {
                let mut found = None;
                for (i, d) in self.support.iter().enumerate() {
                    k.unit()?;
                    if k.equal(&d.reference, reference)? {
                        found = Some(i);
                        break;
                    }
                }
                Id::Library(found.ok_or(E::MissingReference)?)
            }
        };
        Ok(self.canonical(raw))
    }
    pub fn get(&self, id: Id, k: &mut Kernel<'_, '_>) -> Result<Node<'a>, E> {
        match self.canonical(id) {
            Id::Graph(id) => {
                let n = k
                    .find(&self.request.graph.nodes, &id, |n| &n.id)?
                    .ok_or(E::MissingReference)?;
                Ok(Node {
                    id: Id::Graph(id),
                    origin: n.origin,
                    shape: Shape::graph(&n.shape),
                })
            }
            Id::Library(i) => {
                let d = self.support.get(i).ok_or(E::MissingReference)?;
                Ok(Node {
                    id: Id::Library(i),
                    origin: d.origin,
                    shape: Shape::library(&d.shape),
                })
            }
        }
    }
    pub fn index(&self, id: Id, k: &mut Kernel<'_, '_>) -> Result<usize, E> {
        match self.canonical(id) {
            Id::Library(i) => self
                .request
                .graph
                .nodes
                .len()
                .checked_add(i)
                .ok_or(E::Limit),
            Id::Graph(id) => {
                for (i, n) in self.request.graph.nodes.iter().enumerate() {
                    k.unit()?;
                    if n.id == id {
                        return Ok(i);
                    }
                }
                Err(E::MissingReference)
            }
        }
    }
}
pub(in crate::semantic::render::swift) fn token(
    prefix: &str,
    id: Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(prefix, k)?;
    let number = match id {
        Id::Graph(id) => u64::from(id.0),
        Id::Library(i) => {
            out.push("Support", k)?;
            i as u64
        }
    };
    out.unsigned(number, k)
}
