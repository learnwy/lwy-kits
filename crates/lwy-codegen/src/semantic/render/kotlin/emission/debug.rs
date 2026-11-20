use super::debug_support;
use crate::semantic::render::kotlin::emission::ranges::family::{Args, Body, Operation};
use crate::semantic::render::kotlin::emission::structure::source::Spans;
use crate::semantic::render::kotlin::{shape, text};
use crate::semantic::{
    graph::TypeId,
    request::ByteRange,
    symbol::SymbolRole,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
};

type GeneratedDebugSource = ([Option<Operation>; 6], (Vec<u8>, Spans));

pub(super) fn generate(
    id: TypeId,
    plan: &TargetPackagePlanV1,
    support: debug_support::Plan,
    k: &mut Kernel<'_, '_>,
) -> Result<GeneratedDebugSource, E> {
    let mut operations = [None; 6];
    let mut spans: Spans = Default::default();
    let module = support.module_suffix(id).ok_or(E::MissingReference)?;
    let bytes = text::encode(k, |out, k| {
        out.push("package ", k)?;
        out.push(&plan.package.public_entry, k)?;
        out.push(".", k)?;
        out.push(module, k)?;
        out.push("\n\n", k)?;
        let start = out.position();
        if id == support.limits {
            out.push("public class ", k)?;
            shape::ty(out, id, k)?;
            out.push(
                " internal constructor(public val max_depth: UInt, public val max_bytes: ULong)\n",
                k,
            )?;
        } else {
            out.push("public typealias ", k)?;
            shape::ty(out, id, k)?;
            out.push(" = learnwy.app.values.execution.SizeError\n", k)?;
        }
        spans[0] = Some(ByteRange {
            start,
            end: out.position(),
        });
        if id == support.limits {
            let start = out.position();
            out.push("public fun ", k)?;
            shape::ty(out, id, k)?;
            out.push("_make(max_depth: UInt, max_bytes: ULong): ", k)?;
            shape::ty(out, id, k)?;
            out.push(" = ", k)?;
            shape::ty(out, id, k)?;
            out.push("(max_depth, max_bytes)\n", k)?;
            spans[1] = Some(ByteRange {
                start,
                end: out.position(),
            });
        }
        Ok(())
    })?;
    if id == support.limits {
        operations[0] = Some(Operation {
            suffix: "_make",
            role: ValueOperationRoleV1::Make,
            symbol: Some(SymbolRole::Constructor),
            member: None,
            args: Args::Two(support.max_depth, support.max_bytes),
            result: id,
            store: false,
            verdict: None,
            body: Body::DebugLimitsMake,
        });
    }
    Ok((operations, (bytes, spans)))
}
