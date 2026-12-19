use super::*;

pub(super) fn declarations(
    out: &mut Text,
    layout: &Layout<'_>,
    nodes: &[TypeNode],
    k: &mut Kernel<'_, '_>,
) -> Result<ByteRange, E> {
    let id = layout.node.id;
    if layout.tuple() {
        out.push("public class ", k)?;
        name(out, id, "Tag", k)?;
        out.push(" private constructor()\n", k)?;
    }
    wrapper(out, layout, k)?;
    let start = out.position();
    out.push("public class ", k)?;
    name(out, id, "Owner", k)?;
    out.push(" private constructor(\n    @get:kotlin.jvm.JvmSynthetic internal val schema: NominalSchema,\n    @get:kotlin.jvm.JvmSynthetic internal val definition: ", k)?;
    definition_type(out, layout, k)?;
    out.push("\n) {\n", k)?;
    out.push("    @get:kotlin.jvm.JvmSynthetic @set:kotlin.jvm.JvmSynthetic internal lateinit var witness: ValueWitness<", k)?;
    shape::ty(out, id, k)?;
    out.push(">\n", k)?;
    for case in 0..layout.cases() {
        k.unit()?;
        if layout.sum() {
            out.push("    @get:kotlin.jvm.JvmSynthetic @set:kotlin.jvm.JvmSynthetic internal lateinit var c", k)?;
            out.unsigned(case as u64, k)?;
            out.push(": NominalCase<", k)?;
            shape::ty(out, id, k)?;
            out.push(">\n", k)?;
        }
        for field in 0..layout.fields(case) {
            k.unit()?;
            let value = layout.field(case, field, nodes, k)?;
            out.push("    @get:kotlin.jvm.JvmSynthetic @set:kotlin.jvm.JvmSynthetic internal lateinit var ", k)?;
            field_name(out, case, field, k)?;
            out.push(
                if layout.tuple() {
                    ": TupleMember<"
                } else {
                    ": NominalMember<"
                },
                k,
            )?;
            name(out, id, if layout.tuple() { "Tag" } else { "" }, k)?;
            out.push(", ", k)?;
            shape::ty(out, value.ty, k)?;
            out.push(">\n", k)?;
        }
    }
    out.push("    @kotlin.jvm.JvmSynthetic internal fun check(store: ValueStore): Call<Unit> {\n        if (schema.store !== store || !schema.isSealed) {\n            return store.work.failCall(FaultClass.INVALID_FOREIGN_VALUE)\n        }\n        return store.checkOrdinaryEntry()\n    }\n    internal companion object {\n        @kotlin.jvm.JvmSynthetic internal fun issue(schema: NominalSchema, definition: ", k)?;
    definition_type(out, layout, k)?;
    out.push("): ", k)?;
    name(out, id, "Owner", k)?;
    out.push(" = ", k)?;
    name(out, id, "Owner", k)?;
    out.push("(schema, definition)\n    }\n}\n", k)?;
    Ok(ByteRange {
        start,
        end: out.position(),
    })
}

fn definition_type(out: &mut Text, layout: &Layout<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push(
        if layout.tuple() {
            "TupleDefinition<"
        } else {
            "NominalDefinition<"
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

fn wrapper(out: &mut Text, layout: &Layout<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let id = layout.node.id;
    out.push("public class ", k)?;
    shape::ty(out, id, k)?;
    out.push(" private constructor(private val value: ", k)?;
    stored(out, layout, k)?;
    out.push(", private val owner: ", k)?;
    name(out, id, "Owner", k)?;
    out.push(") {\n    public fun clone(): Call<", k)?;
    shape::ty(out, id, k)?;
    out.push("> = when (val result = value.clone()) {\n        is Call.Halted -> result\n        is Call.Completed -> wrap(result.value, owner)\n    }\n    public fun release(): Verdict<Unit, Misuse> = value.release()\n    internal companion object {\n        @kotlin.jvm.JvmSynthetic internal fun representation(owner: ", k)?;
    name(out, id, "Owner", k)?;
    out.push("): Call<ValueWitness<", k)?;
    shape::ty(out, id, k)?;
    out.push(
        if layout.tuple() {
            ">> = owner.definition.representation({ "
        } else {
            ">> = owner.schema.representation(owner.definition, { "
        },
        k,
    )?;
    shape::ty(out, id, k)?;
    out.push("(it, owner) }, { it.value })\n        @kotlin.jvm.JvmSynthetic internal fun unwrap(value: ", k)?;
    shape::ty(out, id, k)?;
    out.push("): ", k)?;
    stored(out, layout, k)?;
    out.push(
        " = value.value\n        @kotlin.jvm.JvmSynthetic internal fun owner(value: ",
        k,
    )?;
    shape::ty(out, id, k)?;
    out.push("): ", k)?;
    name(out, id, "Owner", k)?;
    out.push(
        " = value.owner\n        @kotlin.jvm.JvmSynthetic internal fun wrap(value: ",
        k,
    )?;
    stored(out, layout, k)?;
    out.push(", owner: ", k)?;
    name(out, id, "Owner", k)?;
    out.push("): Call<", k)?;
    shape::ty(out, id, k)?;
    out.push("> = try { Call.Completed(", k)?;
    shape::ty(out, id, k)?;
    out.push("(value, owner)) } catch (_: OutOfMemoryError) {\n            value.release()\n            owner.schema.store.work.failCall(FaultClass.ALLOCATION_FAILED)\n        }\n    }\n}\n", k)
}

fn stored(out: &mut Text, layout: &Layout<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push(
        if layout.tuple() {
            "LTuple<"
        } else {
            "LNominal<"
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
