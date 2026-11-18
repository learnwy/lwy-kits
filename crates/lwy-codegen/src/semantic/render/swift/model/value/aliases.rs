//! Reuse one semantic owner when admitted Graph and Library images are identical.
use super::*;

pub(super) fn resolve(model: &mut Model<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    loop {
        let mut changed = false;
        for i in 0..model.support.len() {
            k.unit()?;
            if model.aliases[i].is_some() {
                continue;
            }
            let support = Shape::library(&model.support[i].shape);
            for n in &model.request.graph.nodes {
                k.unit()?;
                if same(model, support, Shape::graph(&n.shape), k)? {
                    model.aliases[i] = Some(n.id);
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            return Ok(());
        }
    }
}
fn reference(
    model: &Model<'_>,
    a: Reference<'_>,
    b: Reference<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(model.resolve(a, k)? == model.resolve(b, k)?)
}
fn references(
    model: &Model<'_>,
    a: References<'_>,
    b: References<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b.iter()) {
        k.unit()?;
        if !reference(model, a, b, k)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn same(model: &Model<'_>, a: Shape<'_>, b: Shape<'_>, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    if let (Some(a), Some(b)) = (a.identity(), b.identity()) {
        if !k.equal(a.declaration, b.declaration)?
            || a.const_arguments.len() != b.const_arguments.len()
        {
            return Ok(false);
        }
        for (a, b) in a.const_arguments.iter().zip(b.const_arguments) {
            k.unit()?;
            if a != b {
                return Ok(false);
            }
        }
        return references(model, a.type_arguments, b.type_arguments, k);
    }
    Ok(match (a, b) {
        (Shape::Scalar(a), Shape::Scalar(b)) => a == b,
        (Shape::Tuple(a), Shape::Tuple(b)) => references(model, a, b, k)?,
        (
            Shape::Array {
                element: a,
                length: al,
            },
            Shape::Array {
                element: b,
                length: bl,
            },
        ) => al == bl && reference(model, a, b, k)?,
        (Shape::List(a), Shape::List(b))
        | (Shape::Option(a), Shape::Option(b))
        | (Shape::Nullable(a), Shape::Nullable(b))
        | (Shape::Presence(a), Shape::Presence(b))
        | (Shape::Set(a), Shape::Set(b))
        | (Shape::Range(a), Shape::Range(b)) => reference(model, a, b, k)?,
        (Shape::Result { ok: a, error: ae }, Shape::Result { ok: b, error: be })
        | (
            Shape::Outcome {
                success: a,
                error: ae,
            },
            Shape::Outcome {
                success: b,
                error: be,
            },
        )
        | (Shape::Map { key: a, value: ae }, Shape::Map { key: b, value: be }) => {
            reference(model, a, b, k)? && reference(model, ae, be, k)?
        }
        _ => false,
    })
}
