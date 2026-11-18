use super::*;

pub(super) struct FrameRecord {
    pub case: usize,
    pub begin: ByteRange,
    pub finish: ByteRange,
    pub close: ByteRange,
    pub stages: Vec<(TargetParameterV1, ByteRange)>,
}

pub(super) fn source(
    out: &mut Text,
    layout: &Layout<'_>,
    nodes: &[TypeNode],
    case: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<FrameRecord, E> {
    let id = layout.node.id;
    out.push("public class ", k)?;
    frame_name(out, id, case, k)?;
    out.push(" private constructor(private val owner: ", k)?;
    name(out, id, "Owner", k)?;
    out.push(
        ", private val loan: NominalSchemaLoan, private val construction: ",
        k,
    )?;
    construction_type(out, layout, k)?;
    out.push(
        ") {\n    private var closed = false\n    private val retired = Verdict.Ok(Unit)\n",
        k,
    )?;
    let mut stages = Vec::new();
    k.admit_items(layout.fields(case) as u64)?;
    stages
        .try_reserve_exact(layout.fields(case))
        .map_err(|_| E::Limit)?;
    for field in 0..layout.fields(case) {
        k.unit()?;
        let value = layout.field(case, field, nodes, k)?;
        let start = out.position();
        out.push("    public fun stage", k)?;
        out.unsigned(field as u64, k)?;
        out.push("(value: ", k)?;
        shape::ty(out, value.ty, k)?;
        out.push("): Call<LUnit> = construction.set(owner.", k)?;
        field_name(out, case, field, k)?;
        out.push(", value)\n", k)?;
        let parameter = TargetParameterV1 {
            r#type: TargetTypeRefV1::Graph(value.ty),
            ownership: if stored(shape::find(nodes, value.ty, k)?) {
                Ownership::Borrow
            } else {
                Ownership::Value
            },
        };
        stages.push((
            parameter,
            ByteRange {
                start,
                end: out.position(),
            },
        ));
    }
    let start = out.position();
    out.push("    public fun finish(store: ValueStore): Call<", k)?;
    shape::ty(out, id, k)?;
    out.push("> {\n        when (val checked = owner.check(store)) {\n            is Call.Halted -> return checked\n            is Call.Completed -> Unit\n        }\n        return try {\n            when (val result = construction.finish()) {\n                is Call.Halted -> result\n                is Call.Completed -> ", k)?;
    shape::ty(out, id, k)?;
    out.push(
        ".wrap(result.value, owner)\n            }\n        } finally { close() }\n    }\n",
        k,
    )?;
    let finish = ByteRange {
        start,
        end: out.position(),
    };
    let start = out.position();
    out.push("    public fun close(): Verdict<Unit, Misuse> {\n        if (closed) return retired\n        when (val result = construction.close()) {\n            is Verdict.Err -> return result\n            is Verdict.Ok -> Unit\n        }\n        val result = loan.close()\n        if (result is Verdict.Ok) closed = true\n        return result\n    }\n", k)?;
    let close = ByteRange {
        start,
        end: out.position(),
    };
    out.push("    public companion object {\n", k)?;
    let start = out.position();
    out.push(
        if layout.case_visibility(case, k)? == Visibility::Private {
            "        @kotlin.jvm.JvmSynthetic internal fun begin(owner: "
        } else {
            "        public fun begin(owner: "
        },
        k,
    )?;
    name(out, id, "Owner", k)?;
    out.push("): Call<", k)?;
    frame_name(out, id, case, k)?;
    out.push("> {\n            val store = owner.schema.store\n            when (val checked = owner.check(store)) {\n                is Call.Halted -> return checked\n                is Call.Completed -> Unit\n            }\n            val loan = when (val result = owner.schema.retain()) {\n                is Call.Halted -> return result\n                is Call.Completed -> result.value\n            }\n            val construction = when (val result = ", k)?;
    if layout.tuple() {
        out.push("owner.definition.begin()", k)?;
    } else {
        out.push("owner.schema.begin(owner.definition", k)?;
        if layout.sum() {
            out.push(", owner.c", k)?;
            out.unsigned(case as u64, k)?;
        }
        out.push(")", k)?;
    }
    out.push(") {\n                is Call.Halted -> { loan.close(); return result }\n                is Call.Completed -> result.value\n            }\n            return try { Call.Completed(", k)?;
    frame_name(out, id, case, k)?;
    out.push("(owner, loan, construction)) } catch (_: OutOfMemoryError) {\n                construction.close()\n                loan.close()\n                store.work.failCall(FaultClass.ALLOCATION_FAILED)\n            }\n        }\n", k)?;
    let begin = ByteRange {
        start,
        end: out.position(),
    };
    out.push("    }\n}\n", k)?;
    Ok(FrameRecord {
        case,
        begin,
        finish,
        close,
        stages,
    })
}

pub(super) fn frame_name(
    out: &mut Text,
    id: TypeId,
    case: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    name(out, id, "Construction", k)?;
    out.unsigned(case as u64, k)
}
fn construction_type(out: &mut Text, layout: &Layout<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push(
        if layout.tuple() {
            "TupleConstruction<"
        } else {
            "NominalConstruction<"
        },
        k,
    )?;
    name(
        out,
        layout.node.id,
        if layout.tuple() { "Tag" } else { "" },
        k,
    )?;
    out.push(">", k)
}
