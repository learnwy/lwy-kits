//! Actual Library references remain Library references; no fabricated Graph IDs.
use super::text::Text;
use crate::semantic::{
    graph::*,
    target_resource::{wire::closed_wire::Kernel, *},
    target_types::*,
};
use TargetResourceReadErrorV1 as E;

pub(super) fn scalar_reference(
    kind: ScalarKind,
    support: &[SupportTypeDefinitionV1],
    k: &mut Kernel<'_, '_>,
) -> Result<Option<TargetTypeRefV1>, E> {
    for d in support {
        k.unit()?;
        if matches!(d.shape, SupportTypeShapeV1::Scalar(actual) if actual == kind) {
            return k.copy(&d.reference).map(Some);
        }
    }
    Ok(None)
}
pub(super) fn source(
    model: &super::value::Model<'_>,
    marks: &mut super::source_marks::Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for i in 0..model.support.len() {
        k.unit()?;
        let start = out.position();
        let name = super::text::string(k, |out, k| {
            out.push("LwySupport", k)?;
            out.unsigned(i as u64, k)
        })?;
        out.push("public typealias ", k)?;
        out.push(&name, k)?;
        out.push(" = ", k)?;
        super::representation::value(
            model,
            super::value::Id::Library(i),
            super::representation::Position::Value,
            out,
            k,
        )?;
        out.push("\n", k)?;
        marks.declaration(model.support[i].origin, start, out, k)?;
    }
    Ok(())
}
