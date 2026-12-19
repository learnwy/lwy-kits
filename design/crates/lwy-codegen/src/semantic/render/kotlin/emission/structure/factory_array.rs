use crate::semantic::render::kotlin::{shape, text::Text};
use crate::semantic::{
    graph::TypeId,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(in crate::semantic::render::kotlin::emission) fn declaration(
    out: &mut Text,
    id: TypeId,
    element: TypeId,
    length: u64,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("public class ", k)?;
    shape::ty(out, id, k)?;
    out.push(" private constructor(private val owner: LArray<", k)?;
    shape::ty(out, element, k)?;
    out.push(
        ">, private val store: ValueStore) {\n    internal fun at(index: ULong): Call<Verdict<",
        k,
    )?;
    shape::ty(out, element, k)?;
    out.push(", Misuse>> = owner.at(index)\n    internal fun release(): Verdict<Unit, Misuse> = owner.release()\n    internal fun clone(): Call<", k)?;
    shape::ty(out, id, k)?;
    out.push("> = when (val result = owner.clone()) {\n        is Call.Halted -> result\n        is Call.Completed -> try { Call.Completed(", k)?;
    shape::ty(out, id, k)?;
    out.push("(result.value, store)) } catch (_: OutOfMemoryError) {\n            result.value.release()\n            store.work.failCall(learnwy.app.values.execution.FaultClass.ALLOCATION_FAILED)\n        }\n    }\n    internal companion object {\n        @kotlin.jvm.JvmSynthetic internal fun witness(element: ValueWitness<", k)?;
    shape::ty(out, element, k)?;
    out.push(">): ValueWitness<", k)?;
    shape::ty(out, id, k)?;
    out.push("> = ValueWitness.array(element, ", k)?;
    out.unsigned(length, k)?;
    out.push("uL).representation({ store, value -> ", k)?;
    shape::ty(out, id, k)?;
    out.push("(value, store) }, { it.owner })\n        internal fun create(store: ValueStore, witness: ValueWitness<", k)?;
    shape::ty(out, element, k)?;
    out.push(">, values: List<", k)?;
    shape::ty(out, element, k)?;
    out.push(">): Call<Verdict<", k)?;
    shape::ty(out, id, k)?;
    out.push(
        ", Misuse>> =\n            when (val result = LArray.fromValues(store, witness, ",
        k,
    )?;
    out.unsigned(length, k)?;
    out.push("uL, values)) {\n                is Call.Halted -> result\n                is Call.Completed -> when (val admission = result.value) {\n                    is Verdict.Err -> Call.Completed(admission)\n                    is Verdict.Ok -> try { Call.Completed(Verdict.Ok(", k)?;
    shape::ty(out, id, k)?;
    out.push(
        "(admission.value, store))) } catch (_: OutOfMemoryError) {\n                        admission.value.release()\n                        store.work.failCall(learnwy.app.values.execution.FaultClass.ALLOCATION_FAILED)\n                    }\n                }\n            }\n    }\n}\n",
        k,
    )
}
