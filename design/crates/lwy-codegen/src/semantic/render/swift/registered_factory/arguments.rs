//! Closed ordinary constructor operands and original-meter discovery.
use super::*;
const PATCH_ARGUMENT: &str = "GeneratedHostArguments3V1<LUInt64, CoreItem<CorePresenceShape<CoreNullableShape<LString>>>, CoreItem<CorePresenceShape<LJson>>>";
fn patch(model: &Model<'_>, fields: Fields<'_>, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    let mut fields = fields.iter();
    let (Some(count), Some(name), Some(payload), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Ok(false);
    };
    if count.optional
        || !name.optional
        || !payload.optional
        || [count, name, payload]
            .iter()
            .any(|f| f.visibility != Visibility::Public)
    {
        return Ok(false);
    }
    if !matches!(
        model.get(model.resolve(count.ty, k)?, k)?.shape,
        Shape::Scalar(ScalarKind::UInt64)
    ) || !matches!(
        model.get(model.resolve(payload.ty, k)?, k)?.shape,
        Shape::Scalar(ScalarKind::Json)
    ) {
        return Ok(false);
    }
    let Shape::Nullable(child) = model.get(model.resolve(name.ty, k)?, k)?.shape else {
        return Ok(false);
    };
    Ok(matches!(
        model.get(model.resolve(child, k)?, k)?.shape,
        Shape::Scalar(ScalarKind::String)
    ))
}
#[derive(Clone, Copy)]
pub(super) enum Argument {
    Concrete(&'static str),
    NominalList { list: Id, element: Id },
}
pub(super) struct Factory<'a> {
    pub(super) node: Node<'a>,
    pub(super) case: Option<usize>,
    pub(super) argument: Argument,
    pub(super) plan: &'static str,
}
pub(super) fn add<'a>(
    model: &Model<'a>,
    node: Node<'a>,
    case: Option<usize>,
    fields: Fields<'a>,
    entries: &mut Vec<Factory<'a>>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let retained = patch(model, fields, k)?;
    let mut fields = fields.iter();
    let first = fields.next();
    let (argument, plan) = if retained {
        (PATCH_ARGUMENT, "patch")
    } else if first.is_none() {
        ("LUnit", "empty")
    } else if fields.next().is_none() {
        let field = first.ok_or(E::MissingReference)?;
        if field.optional || field.visibility != Visibility::Public {
            return Ok(());
        }
        match model.get(model.resolve(field.ty, k)?, k)?.shape {
            Shape::Scalar(ScalarKind::UInt64) => ("LUInt64", "uint64"),
            Shape::Scalar(ScalarKind::Int64) => ("LInt64", "int64"),
            Shape::Scalar(ScalarKind::Bool) => ("LBool", "bool"),
            Shape::List(child) => {
                let element = model.resolve(child, k)?;
                if model.get(element, k)?.shape.identity().is_none() {
                    return Ok(());
                }
                k.admit_items(1)?;
                entries.try_reserve(1).map_err(|_| E::Limit)?;
                entries.push(Factory {
                    node,
                    case,
                    argument: Argument::NominalList {
                        list: model.resolve(field.ty, k)?,
                        element,
                    },
                    plan: "list",
                });
                return Ok(());
            }
            _ => return Ok(()),
        }
    } else {
        return Ok(());
    };
    k.admit_items(1)?;
    entries.try_reserve(1).map_err(|_| E::Limit)?;
    entries.push(Factory {
        node,
        case,
        argument: Argument::Concrete(argument),
        plan,
    });
    Ok(())
}
pub(super) fn argument(
    model: &Model<'_>,
    f: &Factory<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match f.argument {
        Argument::Concrete(ty) => out.push(ty, k),
        Argument::NominalList { list, .. } => {
            representation::value(model, list, representation::Position::Value, out, k)
        }
    }
}
