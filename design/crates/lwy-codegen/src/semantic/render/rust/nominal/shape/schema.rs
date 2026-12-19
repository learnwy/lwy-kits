use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

fn variable(prefix: &str, id: TypeId, o: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    o.push(prefix, k)?;
    o.unsigned(u64::from(id.0), k)
}
fn visibility(v: Visibility) -> &'static str {
    if v == Visibility::Public {
        "Visibility::Public"
    } else {
        "Visibility::Private"
    }
}
pub(in crate::semantic::render::rust) fn field(
    r: &TypeEmissionRequest,
    f: &RenderedField,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    o.push("FieldSpec { name: ", k)?;
    o.literal(&f.name, k)?;
    o.push(", wire_name: ", k)?;
    o.literal(&f.wire_name, k)?;
    o.push(", access: ", k)?;
    o.push(visibility(f.visibility), k)?;
    o.push(", ty: ", k)?;
    variable("s", rep::field_reference(r, f, k)?, o, k)?;
    o.push(".clone() }", k)
}
pub(super) fn source(
    r: &TypeEmissionRequest,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let has_json = r
        .graph
        .nodes
        .iter()
        .any(|n| matches!(n.shape, TypeShape::Scalar(ScalarKind::Json)));
    super::scalars::source(r, o, k)?;
    let mut declarations = 0u64;
    let mut cases = 1;
    for n in &r.graph.nodes {
        k.unit()?;
        if rep::identity(&n.shape).is_some() {
            declarations += 1;
            cases = cases.max(super::definitions::cases(n));
        }
    }
    o.push(
        "let mut schema = host!(SchemaBuilder::open(work, store, SchemaLimits { types: ",
        k,
    )?;
    o.unsigned(r.graph.nodes.len() as u64, k)?;
    o.push("/*lwy:source-type-count*/, declarations: ", k)?;
    o.unsigned(declarations.max(1), k)?;
    o.push(", cases_per_declaration: ", k)?;
    o.unsigned(cases as u64, k)?;
    o.push(" }));\n", k)?;
    for n in &r.graph.nodes {
        k.unit()?;
        if rep::identity(&n.shape).is_some() {
            variable("let q", n.id, o, k)?;
            o.push(" = host!(schema.declare_schema::<", k)?;
            o.push(&names::ty(n.id, k)?, k)?;
            o.push("Marker>(work, &", k)?;
            variable("I", n.id, o, k)?;
            o.push("));\n", k)?;
            if !n.derives.is_empty() {
                o.push("host!(schema.select_protocols(work,&", k)?;
                variable("q", n.id, o, k)?;
                o.push(",NominalProtocols{", k)?;
                for (field, protocol) in [("equality", "Eq"), ("hash", "Hash"), ("order", "Ord")] {
                    let mut selected = false;
                    for derive in &n.derives {
                        k.unit()?;
                        selected |= derive.protocol == protocol;
                    }
                    o.push(field, k)?;
                    o.push(if selected { ":true," } else { ":false," }, k)?;
                }
                o.push("}));\n", k)?;
            }
        }
    }
    for node in &r.graph.nodes {
        super::callable::declare(node, o, k)?;
    }
    for node in &r.graph.nodes {
        let TypeShape::Tuple(items) = &node.shape else {
            continue;
        };
        if items.is_empty() {
            continue;
        }
        variable("let q", node.id, o, k)?;
        o.push(" = host!(schema.tuple::<", k)?;
        o.push(&names::ty(node.id, k)?, k)?;
        o.push("Marker>(work, ", k)?;
        o.unsigned(items.len() as u64, k)?;
        o.push("));\n", k)?;
    }
    k.admit_items(r.graph.nodes.len() as u64)?;
    let mut ready = Vec::new();
    ready
        .try_reserve_exact(r.graph.nodes.len())
        .map_err(|_| E::Limit)?;
    for n in &r.graph.nodes {
        k.unit()?;
        let nominal = rep::identity(&n.shape).is_some();
        let scalar = matches!(n.shape, TypeShape::Scalar(_));
        let tuple = matches!(n.shape, TypeShape::Tuple(_));
        let callable = matches!(n.shape, TypeShape::Callable(_));
        ready.push(nominal || scalar || tuple || callable);
        if nominal || scalar || tuple || callable {
            variable("let s", n.id, o, k)?;
            if callable {
                o.push(" = checked!(schema.callable_type(&", k)?;
                variable("q", n.id, o, k)?;
            } else if tuple {
                match &n.shape {
                    TypeShape::Tuple(items) if items.is_empty() => {
                        o.push(" = checked!(schema.import(&", k)?;
                        variable("v", rep::scalar(r, ScalarKind::Unit, k)?, o, k)?;
                    }
                    _ => {
                        o.push(" = checked!(schema.tuple_type(&", k)?;
                        variable("q", n.id, o, k)?;
                    }
                }
            } else if nominal {
                o.push(" = checked!(schema.nominal_type(&", k)?;
                variable("q", n.id, o, k)?;
            } else {
                o.push(" = checked!(schema.import(&", k)?;
                variable("v", n.id, o, k)?;
            }
            o.push("));\n", k)?;
        }
    }
    super::composites::source(r, &mut ready, o, k)?;
    super::callable::edges(r, o, k)?;
    for node in &r.graph.nodes {
        let TypeShape::Tuple(items) = &node.shape else {
            continue;
        };
        for (index, child) in items.iter().enumerate() {
            variable("let u", node.id, o, k)?;
            o.push("_", k)?;
            o.unsigned(index as u64, k)?;
            o.push(" = host!(schema.tuple_element(work, &", k)?;
            variable("q", node.id, o, k)?;
            o.push(", ", k)?;
            o.unsigned(index as u64, k)?;
            o.push(", &", k)?;
            variable("s", *child, o, k)?;
            o.push("));\n", k)?;
        }
    }
    for n in &r.graph.nodes {
        k.unit()?;
        let Some(identity) = rep::identity(&n.shape) else {
            continue;
        };
        let mut arguments = identity.type_arguments.iter();
        for (position, formal) in identity.argument_order.iter().enumerate() {
            k.unit()?;
            if !matches!(formal, NominalArgumentV1::Type) {
                continue;
            }
            let child = *arguments.next().ok_or(E::GraphInvalid)?;
            o.push("host!(schema.bind_type_argument(work, &", k)?;
            variable("q", n.id, o, k)?;
            o.push(", ", k)?;
            o.unsigned(position as u64, k)?;
            o.push(", &", k)?;
            variable("s", child, o, k)?;
            o.push("));\n", k)?;
        }
        for i in 0..super::definitions::cases(n) {
            variable("let c", n.id, o, k)?;
            o.push("_", k)?;
            o.unsigned(i as u64, k)?;
            if let TypeShape::Record { fields, .. } = &n.shape {
                o.push(" = host!(schema.case(work, &", k)?;
                variable("q", n.id, o, k)?;
                o.push(
                    ", CaseSpec { tag: \"\", constructor: Visibility::Public }, ",
                    k,
                )?;
                o.unsigned(fields.len() as u64, k)?;
                o.push("));\n", k)?;
                for (index, f) in fields.iter().enumerate() {
                    variable("let t", n.id, o, k)?;
                    o.push("_", k)?;
                    o.unsigned(index as u64, k)?;
                    o.push(" = host!(schema.field(work, &", k)?;
                    variable("c", n.id, o, k)?;
                    o.push("_0, ", k)?;
                    o.unsigned(index as u64, k)?;
                    o.push(", ", k)?;
                    field(r, f, o, k)?;
                    o.push("));\n", k)?;
                }
                continue;
            }
            if matches!(n.shape, TypeShape::Union { .. })
                && super::super::union::general(r, n, i, k)?
            {
                super::super::union::schema(r, n, i, o, k)?;
                continue;
            }
            o.push(" = host!(schema.", k)?;
            match &n.shape {
                TypeShape::Newtype { underlying, .. } => {
                    o.push("newtype(work, &", k)?;
                    variable("q", n.id, o, k)?;
                    o.push(", ", k)?;
                    variable("s", *underlying, o, k)?;
                    o.push(".clone()", k)?;
                }
                shape => {
                    let (tag, access, f) = match shape {
                        TypeShape::Enum { cases, .. } => {
                            (&cases[i].wire_name, cases[i].constructor_visibility, None)
                        }
                        TypeShape::Union { cases, .. } => (
                            &cases[i].tag,
                            cases[i].constructor_visibility,
                            cases[i].fields.first(),
                        ),
                        _ => return Err(E::GraphInvalid),
                    };
                    o.push(if f.is_some() { "case1" } else { "case0" }, k)?;
                    o.push("(work, &", k)?;
                    variable("q", n.id, o, k)?;
                    o.push(", CaseSpec { tag: ", k)?;
                    o.literal(tag, k)?;
                    o.push(", constructor: ", k)?;
                    o.push(visibility(access), k)?;
                    o.push(" }", k)?;
                    if let Some(f) = f {
                        o.push(", ", k)?;
                        field(r, f, o, k)?;
                    }
                }
            }
            o.push("));\n", k)?;
        }
    }
    o.push(
        "/*lwy:source-declare*/\nlet registry = host!(schema.seal(work));\n",
        k,
    )?;
    for n in &r.graph.nodes {
        k.unit()?;
        if let TypeShape::Tuple(items) = &n.shape {
            if !items.is_empty() {
                variable("let t", n.id, o, k)?;
                o.push(" = checked!(registry.tuple_definition(&", k)?;
                variable("q", n.id, o, k)?;
                o.push("));\n", k)?;
                for (index, _) in items.iter().enumerate() {
                    variable("let e", n.id, o, k)?;
                    o.push("_", k)?;
                    o.unsigned(index as u64, k)?;
                    o.push(" = checked!(registry.tuple_member(&", k)?;
                    variable("u", n.id, o, k)?;
                    o.push("_", k)?;
                    o.unsigned(index as u64, k)?;
                    o.push("));\n", k)?;
                }
            }
        }
        if rep::identity(&n.shape).is_some() {
            variable("let d", n.id, o, k)?;
            o.push(" = checked!(registry.definition(&", k)?;
            variable("q", n.id, o, k)?;
            o.push("));\n", k)?;
            for i in 0..super::definitions::cases(n) {
                variable("let p", n.id, o, k)?;
                o.push("_", k)?;
                o.unsigned(i as u64, k)?;
                o.push(" = checked!(registry.", k)?;
                let method = match &n.shape {
                    TypeShape::Record { .. } => "case0",
                    TypeShape::Newtype { .. } => "newtype",
                    TypeShape::Enum { .. } => "case0",
                    TypeShape::Union { cases, .. }
                        if cases[i].fields.is_empty()
                            || super::super::union::general(r, n, i, k)? =>
                    {
                        "case0"
                    }
                    _ => "case1",
                };
                o.push(method, k)?;
                o.push("(&", k)?;
                variable("c", n.id, o, k)?;
                o.push("_", k)?;
                o.unsigned(i as u64, k)?;
                o.push("));\n", k)?;
            }
        }
        if let TypeShape::Record { fields, .. } = &n.shape {
            for (index, _) in fields.iter().enumerate() {
                variable("let f", n.id, o, k)?;
                o.push("_", k)?;
                o.unsigned(index as u64, k)?;
                o.push(" = checked!(registry.field(&", k)?;
                variable("t", n.id, o, k)?;
                o.push("_", k)?;
                o.unsigned(index as u64, k)?;
                o.push("));\n", k)?;
            }
        }
        super::super::union::resolve(r, n, o, k)?;
        variable("let s", n.id, o, k)?;
        o.push(" = checked!(registry.resolve(&", k)?;
        variable("s", n.id, o, k)?;
        o.push("));\n", k)?;
    }
    o.push(
        "/*lwy:source-resolve*/\nCall::Completed(Ok(Self { _memory: memory, _registry: registry, key_seed,\n/*lwy:source-init*/\n",
        k,
    )?;
    if has_json {
        o.push("jsons,\n", k)?;
    }
    for n in &r.graph.nodes {
        variable("s", n.id, o, k)?;
        o.push(",\n", k)?;
        if rep::identity(&n.shape).is_some() {
            variable("d", n.id, o, k)?;
            o.push(",\n", k)?;
            for i in 0..super::definitions::cases(n) {
                variable("p", n.id, o, k)?;
                o.push("_", k)?;
                o.unsigned(i as u64, k)?;
                o.push(",\n", k)?;
            }
        }
    }
    for n in &r.graph.nodes {
        if let TypeShape::Record { fields, .. } = &n.shape {
            for (index, _) in fields.iter().enumerate() {
                variable("f", n.id, o, k)?;
                o.push("_", k)?;
                o.unsigned(index as u64, k)?;
                o.push(",\n", k)?;
            }
        }
    }
    for node in &r.graph.nodes {
        super::super::union::initialize(r, node, o, k)?;
        if let TypeShape::Tuple(items) = &node.shape {
            if !items.is_empty() {
                variable("t", node.id, o, k)?;
                o.push(",\n", k)?;
                for (index, _) in items.iter().enumerate() {
                    variable("e", node.id, o, k)?;
                    o.push("_", k)?;
                    o.unsigned(index as u64, k)?;
                    o.push(",\n", k)?;
                }
            }
        }
    }
    o.push("}))\n", k)
}
