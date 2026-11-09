use super::*;

pub(super) struct OperationRecord {
    pub suffix: String,
    pub role: ValueOperationRoleV1,
    pub member: Option<String>,
    pub parameters: Vec<TargetParameterV1>,
    pub result: TypeId,
    pub ownership: ReturnOwnership,
    pub context: TargetContextV1,
    pub result_kind: KotlinResultV1,
    pub visibility: TargetVisibilityV1,
    pub span: ByteRange,
}

pub(super) fn source(
    out: &mut Text,
    layout: &Layout<'_>,
    nodes: &[TypeNode],
    unit: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<OperationRecord>, E> {
    let id = layout.node.id;
    let mut result = Vec::new();
    let start = out.position();
    out.push("public fun ", k)?;
    name(out, id, "_clone", k)?;
    out.push("(value: ", k)?;
    shape::ty(out, id, k)?;
    out.push("): Call<", k)?;
    shape::ty(out, id, k)?;
    out.push("> = value.clone()\n", k)?;
    record(
        &mut result,
        OperationRecord {
            suffix: text::string(k, |out, k| out.push("_clone", k))?,
            role: ValueOperationRoleV1::Clone,
            member: None,
            parameters: parameters(&[(id, Ownership::Borrow)], k)?,
            result: id,
            ownership: ReturnOwnership::Owned,
            context: TargetContextV1::None,
            result_kind: KotlinResultV1::Call,
            visibility: TargetVisibilityV1::Public,
            span: ByteRange {
                start,
                end: out.position(),
            },
        },
        k,
    )?;
    let start = out.position();
    out.push("public fun ", k)?;
    name(out, id, "_release", k)?;
    out.push("(value: ", k)?;
    shape::ty(out, id, k)?;
    out.push("): Verdict<LUnit, Misuse> = when (val result = value.release()) {\n    is Verdict.Ok -> Verdict.Ok(LUnit)\n    is Verdict.Err -> result\n}\n", k)?;
    record(
        &mut result,
        OperationRecord {
            suffix: text::string(k, |out, k| out.push("_release", k))?,
            role: ValueOperationRoleV1::Release,
            member: None,
            parameters: parameters(&[(id, Ownership::Own)], k)?,
            result: unit,
            ownership: ReturnOwnership::Value,
            context: TargetContextV1::None,
            result_kind: KotlinResultV1::Release,
            visibility: TargetVisibilityV1::Public,
            span: ByteRange {
                start,
                end: out.position(),
            },
        },
        k,
    )?;
    let mut boolean = None;
    for node in nodes {
        k.unit()?;
        if matches!(node.shape, TypeShape::Scalar(ScalarKind::Bool)) {
            boolean = Some(node.id);
            break;
        }
    }
    for case in 0..layout.cases() {
        k.unit()?;
        if layout.sum() {
            if let Some(boolean) = boolean {
                matching(out, layout, case, boolean, &mut result, k)?;
            }
        }
        for field in 0..layout.fields(case) {
            k.unit()?;
            let location = FieldLocation { case, field };
            project(out, layout, nodes, location, false, &mut result, k)?;
            project(out, layout, nodes, location, true, &mut result, k)?;
        }
    }
    for (protocol, kind, suffix, method, role) in [
        (
            protocols::Protocol::Equal,
            ScalarKind::Bool,
            "_equal",
            "equalValues",
            ValueOperationRoleV1::Equal,
        ),
        (
            protocols::Protocol::Order,
            ScalarKind::Int32,
            "_compare",
            "compareValues",
            ValueOperationRoleV1::Compare,
        ),
    ] {
        let mut returned = None;
        for node in nodes {
            k.unit()?;
            if matches!(node.shape,TypeShape::Scalar(actual) if actual==kind) {
                returned = Some(node.id);
                break;
            }
        }
        if let Some(returned) = returned {
            if protocols::supports(nodes, id, protocol, k)? {
                let method = ProtocolMethod {
                    suffix,
                    method,
                    role,
                };
                protocol_source(out, id, returned, method, &mut result, k)?;
            }
        }
    }
    Ok(result)
}

struct ProtocolMethod<'a> {
    suffix: &'a str,
    method: &'a str,
    role: ValueOperationRoleV1,
}
fn protocol_source(
    out: &mut Text,
    id: TypeId,
    returned: TypeId,
    input: ProtocolMethod<'_>,
    records: &mut Vec<OperationRecord>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let ProtocolMethod {
        suffix,
        method,
        role,
    } = input;
    let start = out.position();
    out.push("public fun ", k)?;
    name(out, id, suffix, k)?;
    out.push("(store: ValueStore, left: ", k)?;
    shape::ty(out, id, k)?;
    out.push(", right: ", k)?;
    shape::ty(out, id, k)?;
    out.push("): Call<", k)?;
    shape::ty(out, returned, k)?;
    out.push("> {\n    val owner = ", k)?;
    shape::ty(out, id, k)?;
    out.push(".owner(left)\n    when (val checked = owner.check(store)) {\n        is Call.Halted -> return checked\n        is Call.Completed -> Unit\n    }\n    return owner.witness.",k)?;
    out.push(method, k)?;
    out.push("(store, left, right)\n}\n", k)?;
    record(
        records,
        OperationRecord {
            suffix: text::string(k, |out, k| out.push(suffix, k))?,
            role,
            member: None,
            parameters: parameters(&[(id, Ownership::Borrow), (id, Ownership::Borrow)], k)?,
            result: returned,
            ownership: ReturnOwnership::Value,
            context: TargetContextV1::Call,
            result_kind: KotlinResultV1::Call,
            visibility: TargetVisibilityV1::Public,
            span: ByteRange {
                start,
                end: out.position(),
            },
        },
        k,
    )
}
#[derive(Clone, Copy)]
struct FieldLocation {
    case: usize,
    field: usize,
}
fn project(
    out: &mut Text,
    layout: &Layout<'_>,
    nodes: &[TypeNode],
    input: FieldLocation,
    update: bool,
    result: &mut Vec<OperationRecord>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let FieldLocation { case, field } = input;
    let id = layout.node.id;
    let value = layout.field(case, field, nodes, k)?;
    let suffix = text::string(k, |out, k| {
        out.push(if update { "_update_" } else { "_project_" }, k)?;
        out.unsigned(case as u64, k)?;
        out.push("_", k)?;
        out.unsigned(field as u64, k)
    })?;
    let member = if layout.tuple() {
        Some(text::string(k, |out, k| out.unsigned(field as u64, k))?)
    } else if let Some(name) = value.name {
        Some(text::string(k, |out, k| {
            if let Some(case) = layout.case_name(case) {
                out.push(case, k)?;
                out.push(".", k)?;
            }
            out.push(name, k)
        })?)
    } else {
        None
    };
    let start = out.position();
    visibility(out, value.visibility, k)?;
    name(out, id, &suffix, k)?;
    out.push("(store: ValueStore, value: ", k)?;
    shape::ty(out, id, k)?;
    if update {
        out.push(", replacement: ", k)?;
        shape::ty(out, value.ty, k)?;
    }
    let returns = if update { id } else { value.ty };
    out.push("): Call<", k)?;
    shape::ty(out, returns, k)?;
    owner_check(out, id, k)?;
    if update {
        out.push("    return when (val result = ", k)?;
    } else {
        out.push("    return ", k)?;
    }
    out.push(
        if layout.tuple() {
            "owner.definition."
        } else {
            "owner.schema."
        },
        k,
    )?;
    out.push(if update { "update(" } else { "project(" }, k)?;
    shape::ty(out, id, k)?;
    out.push(".unwrap(value), owner.", k)?;
    field_name(out, case, field, k)?;
    if update {
        out.push(", replacement", k)?;
    }
    out.push(")", k)?;
    if update {
        out.push(
            ") {\n        is Call.Halted -> result\n        is Call.Completed -> ",
            k,
        )?;
        shape::ty(out, id, k)?;
        out.push(".wrap(result.value, owner)\n    }", k)?;
    }
    out.push("\n}\n", k)?;
    let child_ownership = if stored(shape::find(nodes, value.ty, k)?) {
        Ownership::Borrow
    } else {
        Ownership::Value
    };
    let args = [(id, Ownership::Borrow), (value.ty, child_ownership)];
    record(
        result,
        OperationRecord {
            suffix,
            role: if update {
                ValueOperationRoleV1::Update
            } else {
                ValueOperationRoleV1::Project
            },
            member,
            parameters: parameters(&args[..if update { 2 } else { 1 }], k)?,
            result: returns,
            ownership: if update || stored(shape::find(nodes, value.ty, k)?) {
                ReturnOwnership::Owned
            } else {
                ReturnOwnership::Value
            },
            context: TargetContextV1::Call,
            result_kind: KotlinResultV1::Call,
            visibility: target_visibility(value.visibility),
            span: ByteRange {
                start,
                end: out.position(),
            },
        },
        k,
    )
}

fn matching(
    out: &mut Text,
    layout: &Layout<'_>,
    case: usize,
    boolean: TypeId,
    result: &mut Vec<OperationRecord>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let id = layout.node.id;
    let suffix = text::string(k, |out, k| {
        out.push("_matches_", k)?;
        out.unsigned(case as u64, k)
    })?;
    let start = out.position();
    out.push("public fun ", k)?;
    name(out, id, &suffix, k)?;
    out.push("(store: ValueStore, value: ", k)?;
    shape::ty(out, id, k)?;
    out.push("): Call<", k)?;
    shape::ty(out, boolean, k)?;
    owner_check(out, id, k)?;
    out.push("    return owner.schema.matches(", k)?;
    shape::ty(out, id, k)?;
    out.push(".unwrap(value), owner.c", k)?;
    out.unsigned(case as u64, k)?;
    out.push(")\n}\n", k)?;
    record(
        result,
        OperationRecord {
            suffix,
            role: ValueOperationRoleV1::MatchView,
            member: layout
                .case_name(case)
                .map(|name| text::string(k, |out, k| out.push(name, k)))
                .transpose()?,
            parameters: parameters(&[(id, Ownership::Borrow)], k)?,
            result: boolean,
            ownership: ReturnOwnership::Value,
            context: TargetContextV1::Call,
            result_kind: KotlinResultV1::Call,
            visibility: TargetVisibilityV1::Public,
            span: ByteRange {
                start,
                end: out.position(),
            },
        },
        k,
    )
}

fn owner_check(out: &mut Text, id: TypeId, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("> {\n    val owner = ", k)?;
    shape::ty(out, id, k)?;
    out.push(".owner(value)\n    when (val checked = owner.check(store)) {\n        is Call.Halted -> return checked\n        is Call.Completed -> Unit\n    }\n",k)
}
fn parameters(
    values: &[(TypeId, Ownership)],
    k: &mut Kernel<'_, '_>,
) -> Result<Vec<TargetParameterV1>, E> {
    k.admit_items(values.len() as u64)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(values.len())
        .map_err(|_| E::Limit)?;
    for (ty, ownership) in values {
        k.unit()?;
        result.push(TargetParameterV1 {
            r#type: TargetTypeRefV1::Graph(*ty),
            ownership: *ownership,
        });
    }
    Ok(result)
}
fn record(
    values: &mut Vec<OperationRecord>,
    value: OperationRecord,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    k.admit_items(1)?;
    values.try_reserve(1).map_err(|_| E::Limit)?;
    values.push(value);
    Ok(())
}
pub(super) fn target_visibility(value: Visibility) -> TargetVisibilityV1 {
    match value {
        Visibility::Public => TargetVisibilityV1::Public,
        Visibility::Private => TargetVisibilityV1::OwnerModule,
    }
}
fn visibility(out: &mut Text, value: Visibility, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push(
        match value {
            Visibility::Public => "public fun ",
            Visibility::Private => "@kotlin.jvm.JvmSynthetic internal fun ",
        },
        k,
    )
}
