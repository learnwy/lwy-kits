//! One finite shared allocation plan for original graph IDs and concrete support.
use super::{
    kernel::Kernel,
    wire::{Cleanup, Wire},
    wire_write, *,
};
use crate::semantic::{render_control::*, request::*, target_types::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeSet;
/// Shared allocation output; it carries structural DTOs and no checking capability.
pub struct TargetDefinitionClosureV1 {
    /// Total admitted declaration closure.
    pub declarations: Vec<DeclarationBindingV1>,
    /// Dense original-request prefix followed by sorted concrete support.
    pub definitions: Vec<DefinitionV1>,
    /// Total original-TypeId to dense prefix association.
    pub type_map: Vec<TypeMapEntryV1>,
}
/// Allocate complete finite support maps from exact public metadata under bounded control.
pub fn target_definition_closure_v1(
    request: &TypeEmissionRequest,
    api: &TargetTypeApiV1,
    inputs: &TargetResourceInputsV1,
    control: &SourceRenderControlV1<'_>,
) -> Result<TargetDefinitionClosureV1, SourceTypeRenderErrorV1> {
    let mut owner = SourceTargetWorkV1::new(request, control, None)?;
    target_definition_closure_with_work_v1(request, api, inputs, &mut owner)
}
/// Allocate under the target call's existing request/control and total work ceiling.
pub fn target_definition_closure_with_work_v1(
    request: &TypeEmissionRequest,
    api: &TargetTypeApiV1,
    inputs: &TargetResourceInputsV1,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetDefinitionClosureV1, SourceTypeRenderErrorV1> {
    owner.check(request, None)?;
    let work = &mut owner.work;
    let result = {
        let mut k = Kernel {
            work: &mut *work,
            bytes: request.limits.artifact_bytes,
        };
        build(request, Some(api), inputs, &mut k)
    };
    match result {
        Ok(value) => Ok(value),
        Err(error) => work.reject(super::source::mapped(error)),
    }
}
struct Draft {
    declarations: Vec<DeclarationBindingV1>,
    definitions: Vec<DefinitionV1>,
    type_map: Vec<TypeMapEntryV1>,
    cleanup: Cleanup,
}
impl Drop for Draft {
    fn drop(&mut self) {
        std::mem::take(&mut self.declarations).discard(&mut self.cleanup);
        std::mem::take(&mut self.definitions).discard(&mut self.cleanup);
    }
}
pub(super) fn build(
    request: &TypeEmissionRequest,
    api: Option<&TargetTypeApiV1>,
    inputs: &TargetResourceInputsV1,
    k: &mut Kernel<'_, '_>,
) -> Result<TargetDefinitionClosureV1, E> {
    let mut ids = Vec::new();
    k.work
        .admit_items(request.graph.nodes.len() as u64)
        .map_err(|_| E::Limit)?;
    ids.try_reserve_exact(request.graph.nodes.len())
        .map_err(|_| E::Limit)?;
    for node in &request.graph.nodes {
        k.unit()?;
        ids.push(node.id);
    }
    for index in 1..ids.len() {
        let mut at = index;
        while at > 0 {
            k.unit()?;
            if ids[at - 1] < ids[at] {
                break;
            }
            if ids[at - 1] == ids[at] {
                return Err(E::DuplicateKey);
            }
            ids.swap(at - 1, at);
            at -= 1;
        }
    }
    let order = k.order(&inputs.support_types, |support| &support.reference)?;
    let capacity = ids.len().checked_add(order.len()).ok_or(E::Limit)?;
    if capacity as u64 > request.limits.type_nodes {
        return Err(E::Limit);
    }
    let bytes = k.key(inputs)?;
    let cleanup = Cleanup::new(bytes.len().checked_mul(2).ok_or(E::Limit)?)?;
    let mut draft = Draft {
        declarations: Vec::new(),
        definitions: Vec::new(),
        type_map: Vec::new(),
        cleanup,
    };
    draft
        .definitions
        .try_reserve_exact(capacity)
        .map_err(|_| E::Limit)?;
    draft
        .type_map
        .try_reserve_exact(ids.len())
        .map_err(|_| E::Limit)?;
    let definitions = &mut draft.definitions;
    let type_map = &mut draft.type_map;
    let mut map = super::key_index::KeyIndex::new(capacity)?;
    for id in ids {
        k.unit()?;
        let definition = DefinitionIdV1(u32::try_from(definitions.len()).map_err(|_| E::Limit)?);
        let key = k.key(&TargetTypeRefV1::Graph(id))?;
        map.insert(key, definition, k.work)?;
        definitions.push(DefinitionV1 {
            id: definition,
            body: DefinitionBodyV1::RequestNode { type_id: id },
        });
        type_map.push(TypeMapEntryV1 {
            type_id: id,
            definition,
        });
    }
    for index in &order {
        k.unit()?;
        let support = &inputs.support_types[*index];
        if !matches!(support.reference, TargetTypeRefV1::Library { .. }) {
            return Err(E::GraphInvalid);
        }
        let id = DefinitionIdV1(u32::try_from(map.len()).map_err(|_| E::Limit)?);
        let key = k.key(&support.reference)?;
        map.insert(key, id, k.work)?;
    }
    for index in order {
        k.unit()?;
        let support = &inputs.support_types[index];
        let key = k.key(&support.reference)?;
        let id = *map.get(&key, k.work)?.ok_or(E::MissingReference)?;
        let shape = super::shape_map::shape(&support.shape, &map, k)?;
        super::shape_map::bind(&support.reference, &shape, &map, &inputs.declarations, k)?;
        let derives = k.copy(&support.derives)?;
        let reference = k.copy(&support.reference)?;
        definitions.push(DefinitionV1 {
            id,
            body: DefinitionBodyV1::LibraryInstance {
                reference,
                origin: support.origin,
                derives,
                shape,
            },
        });
    }
    if let Some(api) = api {
        let mut used = BTreeSet::new();
        let limit = k.bytes;
        wire_write::visit(api, limit, k.work, &mut |value, work| {
            if let Some(reference) = value.as_any().downcast_ref::<TargetTypeRefV1>() {
                let mut k = Kernel { work, bytes: limit };
                let key = k.key(reference)?;
                used.insert(*map.get(&key, k.work)?.ok_or(E::MissingReference)?);
            }
            Ok(())
        })?;
        loop {
            let before = used.len();
            for support in &inputs.support_types {
                k.unit()?;
                let key = k.key(&support.reference)?;
                let id = *map.get(&key, k.work)?.ok_or(E::MissingReference)?;
                if !used.contains(&id) {
                    continue;
                }
                wire_write::visit(support, limit, k.work, &mut |value, work| {
                    if let Some(reference) = value.as_any().downcast_ref::<TargetTypeRefV1>() {
                        let mut k = Kernel { work, bytes: limit };
                        let key = k.key(reference)?;
                        used.insert(*map.get(&key, k.work)?.ok_or(E::MissingReference)?);
                    }
                    Ok(())
                })?;
            }
            if before == used.len() {
                break;
            }
        }
        for definition in definitions.iter().skip(type_map.len()) {
            k.unit()?;
            if !used.contains(&definition.id) {
                return Err(E::GraphInvalid);
            }
        }
    }
    draft.declarations = k.copy(&inputs.declarations)?;
    k.sort(&mut draft.declarations, |declaration| &declaration.symbol)?;
    k.work.poll().map_err(|_| E::Limit)?;
    Ok(TargetDefinitionClosureV1 {
        declarations: std::mem::take(&mut draft.declarations),
        definitions: std::mem::take(&mut draft.definitions),
        type_map: std::mem::take(&mut draft.type_map),
    })
}
