use super::*;

pub(super) fn record(
    layout: &Layout<'_>,
    nodes: &[TypeNode],
    span: ByteRange,
    path: &str,
    plan: &TargetPackagePlanV1,
    content: &Digest,
    k: &mut Kernel<'_, '_>,
) -> Result<OwnerDeclaration, E> {
    let id = layout.node.id;
    let class = text::string(k, |out, k| name(out, id, "Owner", k))?;
    let mut fields = Vec::new();
    let mut cases = Vec::new();
    for case in 0..layout.cases() {
        k.unit()?;
        if layout.sum() {
            k.admit_items(1)?;
            cases.try_reserve(1).map_err(|_| E::Limit)?;
            let member = text::string(k, |out, k| {
                out.push("c", k)?;
                out.unsigned(case as u64, k)
            })?;
            cases.push(target(id, &member, Some(&class), path, plan, k)?);
        }
        for field in 0..layout.fields(case) {
            k.unit()?;
            let value = layout.field(case, field, nodes, k)?;
            let member = text::string(k, |out, k| field_name(out, case, field, k))?;
            k.admit_items(1)?;
            fields.try_reserve(1).map_err(|_| E::Limit)?;
            fields.push(KotlinOwnerFieldV1 {
                case,
                field,
                ty: value.ty,
                target: target(id, &member, Some(&class), path, plan, k)?,
            });
        }
    }
    let value_class = text::string(k, |out, k| shape::ty(out, id, k))?;
    Ok(OwnerDeclaration {
        owner: KotlinValueOwnerV1 {
            ty: id,
            value: target(id, "", None, path, plan, k)?,
            owner: target(id, "Owner", None, path, plan, k)?,
            owner_span: span,
            marker: target(
                id,
                if layout.tuple() { "Tag" } else { "" },
                None,
                path,
                plan,
                k,
            )?,
            create: target(id, "issue", Some(&class), path, plan, k)?,
            representation: target(id, "representation", Some(&value_class), path, plan, k)?,
            witness: target(id, "witness", Some(&class), path, plan, k)?,
            definition: target(id, "definition", Some(&class), path, plan, k)?,
            fields,
            cases,
            equality: protocols::supports(nodes, id, protocols::Protocol::Equal, k)?,
            key: protocols::supports(nodes, id, protocols::Protocol::Key, k)?,
            order: protocols::supports(nodes, id, protocols::Protocol::Order, k)?,
        },
        artifact: k.copy(content)?,
    })
}
