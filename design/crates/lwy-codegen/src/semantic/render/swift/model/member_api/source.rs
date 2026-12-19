//! Global entries recover only the receiver's retained defining owner.
use super::*;
pub(in crate::semantic::render::swift) fn emit(
    model: &Model<'_>,
    entry: &Entry,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let operation = &entry.operation;
    out.push(
        if operation.visibility == TargetVisibilityV1::Public {
            "public func "
        } else {
            "internal func "
        },
        k,
    )?;
    out.push(&operation.target.name, k)?;
    out.push("(_ value: ", k)?;
    type_ref(model, &TargetTypeRefV1::Graph(operation.type_id), out, k)?;
    if let Body::Update { .. } = entry.body {
        out.push(", _ replacement: ", k)?;
        type_ref(
            model,
            &operation
                .signature
                .parameters
                .get(1)
                .ok_or(E::MissingReference)?
                .r#type,
            out,
            k,
        )?;
    }
    out.push(") throws -> ", k)?;
    type_ref(model, &operation.signature.returns, out, k)?;
    out.push(" {\n    ", k)?;
    match entry.body {
        Body::Validate => {
            out.push("try value.owner.", k)?;
            token("validate", Id::Graph(operation.type_id), out, k)?;
            out.push("(value)\n    return LBool(true)", k)?;
        }
        Body::PairProject(index) => {
            out.push(
                if index == 0 {
                    "return try value.first()"
                } else {
                    "return try value.second()"
                },
                k,
            )?;
        }
        Body::ProductProject(index) => {
            out.push("return try value.owner.", k)?;
            method("productField", operation.type_id, None, index, out, k)?;
            out.push("(value)", k)?;
        }
        Body::Matches(case) => {
            out.push("return LBool(try value.owner.", k)?;
            method("matches", operation.type_id, None, case, out, k)?;
            out.push("(value))", k)?;
        }
        Body::Project { case, index } | Body::Update { case, index } => {
            let update = matches!(entry.body, Body::Update { .. });
            out.push("return try value.owner.", k)?;
            method(
                if update { "update" } else { "project" },
                operation.type_id,
                case,
                index,
                out,
                k,
            )?;
            out.push(
                if update {
                    "(value, replacement)"
                } else {
                    "(value)"
                },
                k,
            )?;
        }
    }
    out.push("\n}\n", k)
}
fn method(
    prefix: &str,
    id: TypeId,
    case: Option<usize>,
    index: usize,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    token(prefix, Id::Graph(id), out, k)?;
    if let Some(case) = case {
        out.push("c", k)?;
        out.unsigned(case as u64, k)?;
    }
    out.push("_", k)?;
    out.unsigned(index as u64, k)
}
fn type_ref(
    model: &Model<'_>,
    reference: &TargetTypeRefV1,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    crate::semantic::render::swift::representation::value(
        model,
        model.resolve(Reference::Supplied(reference), k)?,
        crate::semantic::render::swift::representation::Position::StoredMember,
        out,
        k,
    )
}
