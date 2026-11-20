//! Swift declaration text and the exact span callback.
use super::{Lease, Node, lease};
use crate::semantic::render::swift::{foundation::text::Text, representation};
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

#[derive(Clone, Copy)]
pub(super) enum Key<'a, 'n> {
    Type(&'a Node<'n>),
    Member(&'a crate::semantic::render::swift::model::member_api::Entry),
    Mapping(MappingRole),
    Clone(&'a Node<'n>),
    Release(&'a Node<'n>),
    Equal(&'a Node<'n>),
    Alias(&'n TypeAlias, &'a String),
}

#[expect(
    clippy::too_many_arguments,
    reason = "One emission pass binds checked graph, selected names, exact result references, writer, meter and span recorder."
)]
pub(super) fn source<'n>(
    request: &TypeEmissionRequest,
    nodes: &[Node<'n>],
    aliases: &[(&'n TypeAlias, String)],
    unit: Option<&TargetTypeRefV1>,
    boolean: Option<&TargetTypeRefV1>,
    support: &[crate::semantic::target_resource::SupportTypeDefinitionV1],
    member_entries: &[crate::semantic::render::swift::model::member_api::Entry],
    codec_recipes: &[crate::semantic::render::swift::codec::Recipe],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
    mut record: impl FnMut(
        Key<'_, 'n>,
        Option<ValueOperationRoleV1>,
        OriginId,
        u64,
        u64,
        &mut Kernel<'_, '_>,
    ) -> Result<(), E>,
) -> Result<(), E> {
    let model = crate::semantic::render::swift::model::value::Model::new(request, support, k)?;
    let mut marks = crate::semantic::render::swift::foundation::source_marks::Marks::default();
    out.push("import LwyAppCore\n\n", k)?;
    crate::semantic::render::swift::support::source(&model, &mut marks, out, k)?;
    crate::semantic::render::swift::model::array::source(&model, &mut marks, out, k)?;
    crate::semantic::render::swift::model::nominal::source(&model, &mut marks, out, k)?;
    crate::semantic::render::swift::codec::source(request, codec_recipes, &mut marks, out, k)?;
    for fragment in marks.fragments {
        k.unit()?;
        record(
            Key::Mapping(fragment.role),
            None,
            fragment.origin,
            fragment.start,
            fragment.end,
            k,
        )?;
    }
    for node in nodes {
        k.unit()?;
        let start = out.position();
        out.push("public typealias ", k)?;
        out.push(&node.name, k)?;
        out.push(" = ", k)?;
        representation::image(request, node.node.id, out, k)?;
        out.push("\n", k)?;
        record(
            Key::Type(node),
            None,
            node.node.origin,
            start,
            out.position(),
            k,
        )?;
        if matches!(node.node.shape, TypeShape::Scalar(ScalarKind::Never)) {
            continue;
        }
        let start = out.position();
        out.push("public func ", k)?;
        out.push(&node.clone, k)?;
        out.push("(_ value: ", k)?;
        out.push(&node.name, k)?;
        out.push(") throws -> ", k)?;
        out.push(&node.name, k)?;
        out.push(" {\n    ", k)?;
        match lease(node.node) {
            Lease::Result => out.push("try value.clone().get()", k)?,
            Lease::Throwing => out.push("try value.clone()", k)?,
            Lease::Inline => out.push("value", k)?,
        }
        out.push("\n}\n", k)?;
        record(
            Key::Clone(node),
            Some(ValueOperationRoleV1::Clone),
            node.node.origin,
            start,
            out.position(),
            k,
        )?;
        let start = out.position();
        out.push("public func ", k)?;
        out.push(&node.release, k)?;
        out.push("(_ value: consuming ", k)?;
        out.push(&node.name, k)?;
        out.push(") throws -> ", k)?;
        result_ref(unit.ok_or(E::MissingReference)?, "LUnit", nodes, out, k)?;
        out.push(" {\n", k)?;
        match lease(node.node) {
            Lease::Result => out.push("    _ = try value.release().get()\n", k)?,
            Lease::Throwing => out.push("    try value.release()\n", k)?,
            Lease::Inline => out.push("    _ = value\n", k)?,
        }
        out.push("    return LUnit()\n}\n", k)?;
        record(
            Key::Release(node),
            Some(ValueOperationRoleV1::Release),
            node.node.origin,
            start,
            out.position(),
            k,
        )?;
        if let Some(equal) = &node.equal {
            let start = out.position();
            out.push("public func ", k)?;
            out.push(equal, k)?;
            out.push("(_ left: ", k)?;
            out.push(&node.name, k)?;
            out.push(", _ right: ", k)?;
            out.push(&node.name, k)?;
            out.push(") throws -> ", k)?;
            result_ref(boolean.ok_or(E::MissingReference)?, "LBool", nodes, out, k)?;
            if matches!(
                node.node.shape,
                TypeShape::Scalar(ScalarKind::String | ScalarKind::Bytes)
            ) {
                out.push(" {\n    LBool(try left.equals(right).get())\n}\n", k)?;
            } else {
                out.push(" {\n    LBool(left == right)\n}\n", k)?;
            }
            record(
                Key::Equal(node),
                Some(ValueOperationRoleV1::Equal),
                node.node.origin,
                start,
                out.position(),
                k,
            )?;
        }
    }
    for entry in member_entries {
        k.unit()?;
        let start = out.position();
        crate::semantic::render::swift::model::member_api::emit(&model, entry, out, k)?;
        record(
            Key::Member(entry),
            Some(entry.operation.role),
            entry.origin,
            start,
            out.position(),
            k,
        )?;
    }
    for (alias, name) in aliases {
        k.unit()?;
        let start = out.position();
        out.push(
            if alias.visibility == Visibility::Public {
                "public typealias "
            } else {
                "internal typealias "
            },
            k,
        )?;
        out.push(name, k)?;
        out.push(" = ", k)?;
        type_ref(alias.target, nodes, out, k)?;
        out.push("\n", k)?;
        record(
            Key::Alias(alias, name),
            None,
            alias.origin,
            start,
            out.position(),
            k,
        )?;
    }
    Ok(())
}

fn type_ref(
    id: TypeId,
    nodes: &[Node<'_>],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for node in nodes {
        k.unit()?;
        if node.node.id == id {
            return out.push(&node.name, k);
        }
    }
    Err(E::MissingReference)
}

fn result_ref(
    reference: &TargetTypeRefV1,
    library_image: &str,
    nodes: &[Node<'_>],
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match reference {
        TargetTypeRefV1::Graph(id) => type_ref(*id, nodes, out, k),
        TargetTypeRefV1::Library { .. } => out.push(library_image, k),
    }
}
