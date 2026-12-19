//! Concrete library aliases resolve real carried references, including forward edges.
use super::super::super::{
    native_types::*,
    representation::scalar_storage,
    role_text::{self, TypeName},
    text::TypeScriptTokenV1,
    tokens::Tokens,
};
use crate::semantic::render::typescript::package::core::model::rejected;
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_resource::{
        SourceTargetWorkV1, SupportTypeDefinitionV1, SupportTypeShapeV1 as S,
        TargetResourceReadErrorV1 as E,
    },
    target_types::TargetTypeRefV1,
};

pub(in crate::semantic::render::typescript::package) fn declaration<'a>(
    tokens: &mut Tokens<'a>,
    definition: &'a SupportTypeDefinitionV1,
    names: &'a [TypeName<'a>],
    definitions: &'a [SupportTypeDefinitionV1],
    ports: &NativeNamespaces<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    if matches!(definition.shape, S::Record { .. } | S::Enum { .. }) {
        if let Some(id) = super::super::super::support_images::graph_alias(definition, owner)? {
            tokens.syntax("export type ", owner)?;
            reference(tokens, &definition.reference, names, owner)?;
            tokens.syntax("=", owner)?;
            reference(tokens, &TargetTypeRefV1::Graph(id), names, owner)?;
            return tokens.syntax(";\n", owner);
        }
    }
    if super::support_nominal::ambient(tokens, definition, names, owner)? {
        return Ok(());
    }
    let success = match &definition.shape {
        S::Option(value) | S::Result { ok: value, .. } => Some(value),
        _ => None,
    };
    if let Some(success) = success {
        if affine_success(success, definitions, owner)? {
            return owner.reject(rejected(E::MissingReference));
        }
    }
    tokens.syntax("export type ", owner)?;
    reference(tokens, &definition.reference, names, owner)?;
    tokens.syntax("=", owner)?;
    match &definition.shape {
        S::Scalar(kind) => scalar(tokens, &scalar_storage(*kind), ports, owner)?,
        S::Tuple(children) if children.is_empty() => {
            qualified(tokens, ports.values, "Unit", owner)?
        }
        S::Tuple(children) => {
            qualified(tokens, ports.values, "Tuple", owner)?;
            tokens.syntax("<readonly [", owner)?;
            for (index, child) in children.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.syntax(",", owner)?;
                }
                reference(tokens, child, names, owner)?;
            }
            tokens.syntax("]>", owner)?;
        }
        S::Array { element, length } => {
            qualified(tokens, ports.standard, "FixedArray", owner)?;
            tokens.syntax("<", owner)?;
            reference(tokens, element, names, owner)?;
            tokens.syntax(",", owner)?;
            tokens.push(TypeScriptTokenV1::Unsigned(*length), owner)?;
            tokens.syntax("n>", owner)?;
        }
        S::List(element) | S::Set(element) => {
            qualified(
                tokens,
                ports.standard,
                if matches!(definition.shape, S::List(_)) {
                    "List"
                } else {
                    "SetValue"
                },
                owner,
            )?;
            tokens.syntax("<", owner)?;
            reference(tokens, element, names, owner)?;
            tokens.syntax(">", owner)?;
        }
        S::Map { key, value } => {
            qualified(tokens, ports.standard, "MapValue", owner)?;
            tokens.syntax("<", owner)?;
            reference(tokens, key, names, owner)?;
            tokens.syntax(",", owner)?;
            reference(tokens, value, names, owner)?;
            tokens.syntax(">", owner)?;
        }
        S::Option(value) | S::Nullable(value) | S::Presence(value) => {
            qualified(tokens, ports.standard, "AbsenceValue", owner)?;
            tokens.syntax("<", owner)?;
            reference(tokens, value, names, owner)?;
            tokens.syntax(",", owner)?;
            tokens.string(
                match definition.shape {
                    S::Option(_) => "option",
                    S::Nullable(_) => "nullable",
                    _ => "presence",
                },
                owner,
            )?;
            tokens.syntax(">", owner)?;
        }
        S::Result { ok, error } => {
            qualified(tokens, ports.standard, "ResultValue", owner)?;
            tokens.syntax("<", owner)?;
            reference(tokens, ok, names, owner)?;
            tokens.syntax(",", owner)?;
            reference(tokens, error, names, owner)?;
            tokens.syntax(">", owner)?;
        }
        S::Range(integer) => {
            let kind = integer_kind(integer, definitions, owner)?;
            qualified(tokens, ports.standard, "Range", owner)?;
            tokens.syntax("<", owner)?;
            tokens.string(kind, owner)?;
            tokens.syntax(">", owner)?;
        }
        // Nominal/affine/callable images need their original typed image, rather
        // than a structural host alias. Never erase them into Value<unknown>.
        _ => return owner.reject(rejected(E::MissingReference)),
    }
    tokens.syntax(";\n", owner)
}

/// A success envelope may end in a graph node or another carried support body.
/// Keep it affine when either route reaches an affine terminal; no recursive
/// expansion or fake Graph TypeId is introduced for a library reference.
fn affine_success(
    value: &TargetTypeRefV1,
    definitions: &[SupportTypeDefinitionV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    #[derive(Clone, Copy)]
    enum Cursor<'a> {
        Graph(TypeId),
        Reference(&'a TargetTypeRefV1),
    }
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let bound = request
                .graph
                .nodes
                .len()
                .checked_add(definitions.len())
                .ok_or(E::Limit)?;
            let mut cursor = Cursor::Reference(value);
            for _ in 0..=bound {
                k.unit()?;
                let id = match cursor {
                    Cursor::Graph(id) => Some(id),
                    Cursor::Reference(TargetTypeRefV1::Graph(id)) => Some(*id),
                    _ => None,
                };
                if let Some(id) = id {
                    let node = k
                        .find(&request.graph.nodes, &id, |node| &node.id)?
                        .ok_or(E::MissingReference)?;
                    cursor = match node.shape {
                        TypeShape::Task { .. }
                        | TypeShape::Resource(_)
                        | TypeShape::Stream { .. } => return Ok(true),
                        TypeShape::Option(value)
                        | TypeShape::Result { ok: value, .. }
                        | TypeShape::Outcome { success: value, .. } => Cursor::Graph(value),
                        _ => return Ok(false),
                    };
                } else {
                    let Cursor::Reference(reference) = cursor else {
                        unreachable!("graph cursor handled above");
                    };
                    let definition = k
                        .find(definitions, reference, |definition| &definition.reference)?
                        .ok_or(E::MissingReference)?;
                    cursor = match &definition.shape {
                        S::Task { .. } | S::Resource(_) | S::Stream { .. } => return Ok(true),
                        S::Option(value)
                        | S::Result { ok: value, .. }
                        | S::Outcome { success: value, .. } => Cursor::Reference(value),
                        _ => return Ok(false),
                    };
                }
            }
            Ok(false)
        },
        rejected,
    )
}

fn reference<'a>(
    tokens: &mut Tokens<'a>,
    reference: &TargetTypeRefV1,
    names: &'a [TypeName<'a>],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(role_text::name(reference, names, owner)?, owner)
}

fn integer_kind(
    reference: &TargetTypeRefV1,
    definitions: &[SupportTypeDefinitionV1],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<&'static str, SourceTypeRenderErrorV1> {
    let request = owner.request();
    owner.with_wire(
        request,
        |k| {
            let kind = match reference {
                TargetTypeRefV1::Graph(id) => {
                    let node = k
                        .find(&request.graph.nodes, id, |node| &node.id)?
                        .ok_or(E::MissingReference)?;
                    let TypeShape::Scalar(kind) = node.shape else {
                        return Err(E::ProjectionMismatch);
                    };
                    kind
                }
                TargetTypeRefV1::Library { .. } => {
                    let definition = k
                        .find(definitions, reference, |definition| &definition.reference)?
                        .ok_or(E::MissingReference)?;
                    let S::Scalar(kind) = definition.shape else {
                        return Err(E::ProjectionMismatch);
                    };
                    kind
                }
            };
            super::super::super::family_source::integer_kind(&scalar_storage(kind))
                .ok_or(E::ProjectionMismatch)
        },
        rejected,
    )
}

#[cfg(test)]
mod tests;

pub(in crate::semantic::render::typescript::package) fn runtime_declaration<'a>(
    tokens: &mut Tokens<'a>,
    image: &'a super::super::super::support_images::SupportImage<'a>,
    names: &'a [TypeName<'a>],
    definitions: &'a [SupportTypeDefinitionV1],
    input: &super::super::super::family_source::FamilyInput<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    use super::super::super::support_images::SupportKind;
    if let SupportKind::CodecNative(kind) = image.kind {
        let Some((_, native, _)) = super::super::super::support_images::codec_member(kind) else {
            return owner.reject(rejected(E::ProjectionMismatch));
        };
        tokens.syntax("export type ", owner)?;
        tokens.identifier(&image.names.local, owner)?;
        tokens.syntax("=", owner)?;
        qualified(tokens, input.namespaces.standard, native, owner)?;
        return tokens.syntax(";\n", owner);
    }
    if let SupportKind::CodecHostResult { value, error } = image.kind {
        tokens.syntax("export type ", owner)?;
        tokens.identifier(&image.names.local, owner)?;
        tokens.syntax("=", owner)?;
        qualified(tokens, input.namespaces.values, "Result", owner)?;
        tokens.syntax("<", owner)?;
        reference(tokens, value, names, owner)?;
        tokens.syntax(",", owner)?;
        reference(tokens, error, names, owner)?;
        return tokens.syntax(">;\n", owner);
    }
    if super::support_nominal::runtime(tokens, image, input, owner)? {
        return Ok(());
    }
    declaration(
        tokens,
        image.definition,
        names,
        definitions,
        &input.namespaces,
        owner,
    )
}

/// Native view classification comes from the same typed recipe used by its body.
#[cfg(test)]
pub(in crate::semantic::render::typescript::package) fn native_declaration<'a>(
    t: &mut Tokens<'a>,
    definition: &'a SupportTypeDefinitionV1,
    names: &'a [TypeName<'a>],
    ports: &NativeNamespaces<'a>,
    plans: &[super::super::super::native_members::NativeMemberPlan<'_>],
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<bool, SourceTypeRenderErrorV1> {
    use super::super::super::{
        native_members::NativeRecipe as N, signature_plan::ReferencePlan as R,
    };
    for plan in plans {
        let (result, first, second) = match plan.recipe {
            N::OptionalProject { result, child, .. } => (result, child, None),
            N::ResultProject {
                result,
                value,
                error,
                ..
            } => (result, value, Some(error)),
            _ => continue,
        };
        let reference = R::Supplied(&definition.reference);
        if !super::super::super::native_members::same_reference(result, reference, w)? {
            continue;
        }
        t.syntax("export type ", w)?;
        reference_name(t, &definition.reference, names, w)?;
        t.syntax("=", w)?;
        qualified(
            t,
            if second.is_some() {
                ports.values
            } else {
                ports.runtime
            },
            if second.is_some() {
                "Result"
            } else {
                "NativeOptionalV1"
            },
            w,
        )?;
        t.syntax("<", w)?;
        planned_reference(t, first, names, w)?;
        if let Some(second) = second {
            t.syntax(",", w)?;
            planned_reference(t, second, names, w)?;
        }
        t.syntax(">;\n", w)?;
        return Ok(true);
    }
    Ok(false)
}
#[cfg(test)]
fn reference_name<'a>(
    t: &mut Tokens<'a>,
    r: &TargetTypeRefV1,
    n: &'a [TypeName<'a>],
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    reference(t, r, n, w)
}
#[cfg(test)]
fn planned_reference<'a>(
    t: &mut Tokens<'a>,
    r: super::super::super::signature_plan::ReferencePlan<'_>,
    n: &'a [TypeName<'a>],
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    use super::super::super::signature_plan::ReferencePlan as R;
    match r {
        R::Graph(id) => reference(t, &TargetTypeRefV1::Graph(id), n, w),
        R::Supplied(r) => reference(t, r, n, w),
    }
}
