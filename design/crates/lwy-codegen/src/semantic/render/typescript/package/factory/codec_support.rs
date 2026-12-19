//! Resolve Codec value-port support from the exact selected operation ABIs.
use super::super::super::support_images::{CodecReference, CodecSupport};
use crate::semantic::render::typescript::package::core::model::rejected;
use crate::semantic::{
    graph::{ScalarKind, TypeShape},
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        SourceTargetWorkV1, SupportTypeDefinitionV1, SupportTypeShapeV1,
        TargetResourceReadErrorV1 as E,
    },
    target_types::{TargetTypeRefV1, TypeOperationV1, ValueOperationRoleV1 as Role},
};

/// Compact graph/support indices never borrow provisional output during later emission.
pub(in crate::semantic::render::typescript::package) fn references(
    operations: &[TypeOperationV1],
    selected: &[Option<usize>],
    support: &[SupportTypeDefinitionV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<CodecSupport>, SourceTypeRenderErrorV1> {
    if operations.len() != selected.len() {
        return owner.reject(rejected(E::ProjectionMismatch));
    }
    let request = owner.request();
    owner.admit_items(request.codecs.len() as u64)?;
    let mut result = Vec::new();
    if result.try_reserve_exact(request.codecs.len()).is_err() {
        return owner.reject(rejected(E::Limit));
    }
    for (index, codec) in request.codecs.iter().enumerate() {
        owner.unit()?;
        let mut any = false;
        for item in selected {
            owner.unit()?;
            any |= *item == Some(index);
        }
        if !any {
            continue;
        }
        let mut refs = [None, None];
        for (slot, (role, expected)) in [
            (Role::CodecDecode, ScalarKind::Bytes),
            (Role::CodecFromJson, ScalarKind::Json),
        ]
        .into_iter()
        .enumerate()
        {
            let mut found = None;
            for (operation, selected_index) in operations.iter().zip(selected) {
                owner.unit()?;
                if *selected_index != Some(index) || operation.role != role {
                    continue;
                }
                if operation.type_id != codec.root || found.is_some() {
                    return owner.reject(rejected(E::ProjectionMismatch));
                }
                let Some(parameter) = operation.signature.parameters.first() else {
                    return owner.reject(rejected(E::ProjectionMismatch));
                };
                found = Some(&parameter.r#type);
            }
            let Some(reference) = found else {
                return owner.reject(rejected(E::MissingReference));
            };
            refs[slot] = Some(owner.with_wire(request, |k| {
                match reference {
                    TargetTypeRefV1::Graph(id) => {
                        let node = k.find(&request.graph.nodes, id, |entry| &entry.id)?
                            .ok_or(E::MissingReference)?;
                        if !matches!(&node.shape, TypeShape::Scalar(kind) if *kind == expected) {
                            return Err(E::ProjectionMismatch);
                        }
                        Ok(CodecReference::Graph(*id))
                    }
                    TargetTypeRefV1::Library { .. } => {
                        let mut found = None;
                        for (support_index, definition) in support.iter().enumerate() {
                            k.unit()?;
                            if k.equal(&definition.reference, reference)? {
                                if found.is_some() { return Err(E::DuplicateKey); }
                                if !matches!(&definition.shape, SupportTypeShapeV1::Scalar(kind) if *kind == expected) {
                                    return Err(E::ProjectionMismatch);
                                }
                                found = Some(support_index);
                            }
                        }
                        Ok(CodecReference::Support(found.ok_or(E::MissingReference)?))
                    }
                }
            }, rejected)?);
        }
        let [Some(bytes), Some(json)] = refs else {
            return owner.reject(rejected(E::MissingReference));
        };
        result.push(CodecSupport {
            request_index: index,
            bytes,
            json,
        });
    }
    Ok(result)
}
