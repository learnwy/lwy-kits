//! One actual cell operand drives registration, capture and every collection attachment.
use crate::semantic::render::typescript::factory::factory_source::{
    model::*,
    syntax::{ids, rejected},
};
use crate::semantic::render::typescript::{
    family_source::{self, RepresentationUse},
    native_members::NativeRecipe,
    native_types::NativeType,
    signature_plan::ReferencePlan,
    text::TypeScriptTokenV1,
    tokens::Tokens,
};
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::*,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as E},
    target_types::*,
};
pub(in crate::semantic::render::typescript::factory::factory_source) struct Node<'a, 'f> {
    pub entry: usize,
    pub registration: GeneratedBodyAdapterInputV1<'f>,
    pub receiver: GeneratedBodyRepresentationInputV1<'f>,
    pub issuer: GeneratedBodyRepresentationInputV1<'f>,
    pub contribution: GeneratedBodyAdapterInputV1<'f>,
    pub consumers: Vec<Consumer<'a, 'f>>,
}
pub(in crate::semantic::render::typescript::factory::factory_source) struct Consumer<'a, 'f> {
    pub family: &'a NativeType<'a>,
    pub kind: GeneratedPrivateHashConsumerKindV1,
    pub attachment: &'f TargetHelperBindingV1,
    pub label: u32,
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn is_hash(
    entry: &LeafFactoryEntry<'_, '_>,
) -> bool {
    matches!(entry.basis,FactoryEntryBasis::TypeOperation(o) if o.role==ValueOperationRoleV1::HashInternal)
}
fn attachment<'f>(
    input: &FactoryInput<'_, 'f>,
    kind: GeneratedPrivateHashConsumerKindV1,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<&'f TargetHelperBindingV1, SourceTypeRenderErrorV1> {
    let Some(options) = input.native_options else {
        return w.reject(rejected(E::MissingReference));
    };
    let family = match kind {
        GeneratedPrivateHashConsumerKindV1::MapKey => "map",
        GeneratedPrivateHashConsumerKindV1::SetElement => "set",
    };
    w.with_wire(
        w.request(),
        |k| {
            let mut found = None;
            for binding in &options.bindings {
                k.unit()?;
                if binding.target.module.len() != 2
                    || !k
                        .compare_bytes(
                            binding.target.module[0].as_bytes(),
                            b"GeneratedModuleBinderV1",
                        )?
                        .is_eq()
                    || !k
                        .compare_bytes(binding.target.module[1].as_bytes(), family.as_bytes())?
                        .is_eq()
                    || !k
                        .compare_bytes(binding.target.name.as_bytes(), b"usePrivateHash")?
                        .is_eq()
                {
                    continue;
                }
                if found.is_some() {
                    return Err(E::DuplicateKey);
                }
                if binding.target.kind != TargetSymbolKindV1::Function
                    || binding.convention != TargetConventionV1::Leaf
                    || !k.equal(&binding.target.package, input.imports.runtime)?
                {
                    return Err(E::HelperMismatch);
                }
                found = Some(binding);
            }
            found.ok_or(E::MissingReference)
        },
        rejected,
    )
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn plan<'a, 'f: 'a>(
    input: &FactoryInput<'a, 'f>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<Node<'a, 'f>>, SourceTypeRenderErrorV1> {
    w.admit_items(input.entries.len() as u64)?;
    let mut nodes = Vec::new();
    if nodes.try_reserve_exact(input.entries.len()).is_err() {
        return w.reject(rejected(E::Limit));
    }
    let mut label = u32::try_from(input.entries.len())
        .ok()
        .and_then(|n| n.checked_mul(2))
        .and_then(|n| n.checked_add(2))
        .and_then(|n| n.checked_add(u32::try_from(input.families.types.len()).ok()?))
        .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    for (index, entry) in input.entries.iter().enumerate() {
        w.unit()?;
        if !is_hash(entry) {
            continue;
        }
        let family_source::LeafPort::Native(native) = entry.port else {
            return w.reject(rejected(E::ProjectionMismatch));
        };
        let Some(native) = input.native_members.get(native) else {
            return w.reject(rejected(E::MissingReference));
        };
        let NativeRecipe::Hash { registration, .. } = native.recipe else {
            return w.reject(rejected(E::ProjectionMismatch));
        };
        let contribution = entry.adapters.direct_helper()?;
        w.with_wire(
            w.request(),
            |k| {
                if k.equal(
                    registration,
                    entry
                        .adapters
                        .direct_wrapper()
                        .map_err(|_| E::HelperMismatch)?
                        .binding,
                )? {
                    Ok(())
                } else {
                    Err(E::HelperMismatch)
                }
            },
            rejected,
        )?;
        let [receiver, issuer, _] = entry.adapters.direct_wrapper()?.representations else {
            return w.reject(rejected(E::ProjectionMismatch));
        };
        let mut consumers = Vec::new();
        w.admit_items(input.families.types.len() as u64)?;
        if consumers
            .try_reserve_exact(input.families.types.len())
            .is_err()
        {
            return w.reject(rejected(E::Limit));
        }
        for collection in &w.request().graph.nodes {
            w.unit()?;
            let kind = match collection.shape {
                TypeShape::Map { key, .. } if key == native.receiver => {
                    Some(GeneratedPrivateHashConsumerKindV1::MapKey)
                }
                TypeShape::Set(element) if element == native.receiver => {
                    Some(GeneratedPrivateHashConsumerKindV1::SetElement)
                }
                _ => None,
            };
            let Some(kind) = kind else { continue };
            let family = crate::semantic::render::typescript::native_types::find(
                collection.id,
                input.families.types,
                w,
            )?;
            consumers.push(Consumer {
                family,
                kind,
                attachment: attachment(input, kind, w)?,
                label,
            });
            label = label
                .checked_add(1)
                .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
        }
        nodes.push(Node {
            entry: index,
            registration: entry.adapters.direct_wrapper()?,
            receiver: *receiver,
            issuer: *issuer,
            contribution,
            consumers,
        });
    }
    Ok(nodes)
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn definition<'a, 'f: 'a>(
    t: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    entry: &LeafFactoryEntry<'a, 'f>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let family_source::LeafPort::Native(index) = entry.port else {
        return w.reject(rejected(E::ProjectionMismatch));
    };
    let native = &input.native_members[index];
    let NativeRecipe::Hash { unit, .. } = native.recipe else {
        return w.reject(rejected(E::ProjectionMismatch));
    };
    t.syntax(";const definition={...selectedDefinition,receiver:", w)?;
    family_source::image_representation(
        t,
        ReferencePlan::Graph(native.receiver),
        input.families,
        RepresentationUse::SelectedValue,
        w,
    )?;
    t.syntax(",issuer:lwyHashIssuer.value,contribution:helper,arguments:[{mode:\"borrow\" as const,representation:",w)?;
    family_source::image_representation(
        t,
        ReferencePlan::Graph(native.receiver),
        input.families,
        RepresentationUse::SelectedValue,
        w,
    )?;
    t.syntax(".argumentRepresentation},{mode:\"borrow\" as const,representation:lwyHashIssuer.value}] as const,result:",w)?;
    family_source::image_representation(
        t,
        unit,
        input.families,
        RepresentationUse::SelectedValue,
        w,
    )?;
    t.syntax(",helpers:[helper]};const plan=binder.arguments(definition.arguments);if(plan.kind===\"err\")return plan;\n",w)
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn registered<'a, 'f: 'a>(
    t: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    entry: &LeafFactoryEntry<'a, 'f>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let FactoryEntryBasis::TypeOperation(operation) = entry.basis else {
        return w.reject(rejected(E::ProjectionMismatch));
    };
    ids(
        t,
        input.imports.runtime_namespace,
        "RegisteredPrivateHashV1",
        w,
    )?;
    t.syntax("<", w)?;
    t.identifier(
        crate::semantic::render::typescript::role_text::name(
            &operation.signature.parameters[0].r#type,
            input.types,
            w,
        )?,
        w,
    )?;
    t.syntax(">", w)
}
pub(in crate::semantic::render::typescript::factory::factory_source) fn attachments<'a, 'f: 'a>(
    t: &mut Tokens<'a>,
    input: &FactoryInput<'a, 'f>,
    nodes: &[Node<'a, 'f>],
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    for node in nodes {
        for consumer in &node.consumers {
            w.unit()?;
            t.push(
                TypeScriptTokenV1::SpanStart {
                    label: consumer.label,
                    origin: input.entries[node.entry].origin,
                },
                w,
            )?;
            statement(t, node, consumer, w)?;
            t.push(TypeScriptTokenV1::SpanEnd(consumer.label), w)?;
        }
    }
    Ok(())
}

fn statement<'a>(
    t: &mut Tokens<'a>,
    node: &Node<'a, '_>,
    consumer: &Consumer<'a, '_>,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    t.syntax("{const attached=", w)?;
    t.identifier(consumer.family.binding, w)?;
    t.syntax(".value.usePrivateHash(", w)?;
    t.push(
        TypeScriptTokenV1::ParameterName(
            u32::try_from(node.entry)
                .map_err(|_| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?,
        ),
        w,
    )?;
    t.syntax(".value);if(attached.kind===\"err\")return attached;}\n", w)
}

pub(in crate::semantic::render::typescript::factory::factory_source) fn retain_calls<'a, 'f: 'a>(
    input: &FactoryInput<'a, 'f>,
    nodes: &[Node<'a, 'f>],
    spans: &[crate::semantic::render::typescript::text::TypeScriptMarkedSpanV1],
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<GeneratedPrivateHashCallV1<'f>>, SourceTypeRenderErrorV1> {
    let mut count = 0usize;
    for node in nodes {
        w.unit()?;
        count = count
            .checked_add(node.consumers.len())
            .ok_or_else(|| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    }
    w.admit_items(count as u64)?;
    let mut calls = Vec::new();
    calls
        .try_reserve_exact(count)
        .map_err(|_| SourceTypeRenderErrorV1::Rejected(rejected(E::Limit)))?;
    for node in nodes {
        w.unit()?;
        let entry = &input.entries[node.entry];
        let FactoryEntryBasis::TypeOperation(operation) = entry.basis else {
            return w.reject(rejected(E::ProjectionMismatch));
        };
        if operation.role != ValueOperationRoleV1::HashInternal {
            return w.reject(rejected(E::ProjectionMismatch));
        }
        for consumer in &node.consumers {
            w.unit()?;
            let mut tokens = Tokens::new();
            statement(&mut tokens, node, consumer, w)?;
            let tokens = tokens.finish();
            let text = crate::semantic::render::typescript::text::emit_typescript_declaration_text_with_work_v1(
                &[crate::semantic::render::typescript::text::TypeScriptDeclarationV1 {
                    tokens: &tokens,
                    origin: entry.origin,
                }],
                w,
            )?;
            let (factory, member_path) = w.with_wire(
                w.request(),
                |k| {
                    k.admit_items(2).map_err(|_| E::Limit)?;
                    let mut path = Vec::new();
                    path.try_reserve_exact(2).map_err(|_| E::Limit)?;
                    path.push(super::artifacts::copy_text(entry.member, k)?);
                    path.push(super::artifacts::copy_text("compiler", k)?);
                    Ok((k.copy(input.export)?, path))
                },
                rejected,
            )?;
            calls.push(GeneratedPrivateHashCallV1::from_emission(
                consumer.family.source.id,
                operation.type_id,
                consumer.kind,
                factory,
                member_path,
                consumer.attachment,
                super::artifacts::span(consumer.label, spans, w)?,
                text.bytes,
            ));
        }
    }
    Ok(calls)
}
