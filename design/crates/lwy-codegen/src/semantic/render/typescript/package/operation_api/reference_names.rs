//! Concrete graph/library references retain real identities while names remain local.
use super::super::super::{
    names::{self, GraphName},
    role_text::TypeName,
};
use crate::semantic::render::typescript::package::core::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, SupportTypeDefinitionV1},
    target_types::TargetTypeRefV1,
};

pub(in crate::semantic::render::typescript::package) struct ReferenceNames<'a> {
    source_graph: &'a [GraphName],
    definitions: &'a [SupportTypeDefinitionV1],
    graph: Vec<TargetTypeRefV1>,
    support: Vec<String>,
}
impl<'a> ReferenceNames<'a> {
    pub(in crate::semantic::render::typescript::package) fn support(&self) -> &[String] {
        &self.support
    }
    pub(in crate::semantic::render::typescript::package) fn new(
        graph: &'a [GraphName],
        support: &'a [SupportTypeDefinitionV1],
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        let mut references = reserve(graph.len(), owner)?;
        for name in graph {
            owner.unit()?;
            references.push(TargetTypeRefV1::Graph(name.id));
        }
        let mut names = reserve(support.len(), owner)?;
        let request = owner.request();
        for (index, _) in support.iter().enumerate() {
            owner.unit()?;
            names.push(owner.with_wire(
                request,
                |k| names::indexed("LSupport_S", index, k),
                rejected,
            )?);
        }
        Ok(Self {
            source_graph: graph,
            definitions: support,
            graph: references,
            support: names,
        })
    }
    pub(in crate::semantic::render::typescript::package) fn borrow<'s>(
        &'s self,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<TypeName<'s>>, SourceTypeRenderErrorV1> {
        let count = self
            .graph
            .len()
            .checked_add(self.support.len())
            .ok_or_else(|| {
                SourceTypeRenderErrorV1::Rejected(rejected(
                    crate::semantic::target_resource::TargetResourceReadErrorV1::Limit,
                ))
            })?;
        let mut names = reserve(count, owner)?;
        for (reference, name) in self.graph.iter().zip(self.source_graph) {
            owner.unit()?;
            names.push(TypeName {
                reference,
                local: &name.local,
            });
        }
        for (definition, name) in self.definitions.iter().zip(&self.support) {
            owner.unit()?;
            names.push(TypeName {
                reference: &definition.reference,
                local: name,
            });
        }
        Ok(names)
    }
}
