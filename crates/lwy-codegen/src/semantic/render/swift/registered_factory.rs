//! Ordinary host companions from actual public Graph constructors, never Source admission.
use super::{
    nominal::{members, token, value_name},
    representation,
    source_marks::Marks,
    text::Text,
    value::{Fields, Id, Model, Node, Shape},
};
use crate::semantic::{
    graph::{ScalarKind, Visibility},
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

mod arguments;
use arguments::{Argument, Factory, add, argument};

const PATCH_PARAMETERS: &str = ", _ count: LUInt64, _ name: CoreItem<CorePresenceShape<CoreNullableShape<LString>>>, _ payload: CoreItem<CorePresenceShape<LJson>>";
const PATCH_TYPES: &str = ", LUInt64, CoreItem<CorePresenceShape<CoreNullableShape<LString>>>, CoreItem<CorePresenceShape<LJson>>";
fn name(prefix: &str, f: &Factory<'_>, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    members::name(prefix, f.node.id, f.case, 0, out, k)
}
fn result(f: &Factory<'_>, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    value_name(f.node.id, out, k)
}
fn pair(
    model: &Model<'_>,
    f: &Factory<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    argument(model, f, out, k)?;
    out.push(", ", k)?;
    result(f, out, k)
}
fn argument_plan(f: &Factory<'_>, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if f.plan == "patch" || f.plan == "list" {
        name("arguments", f, out, k)
    } else {
        out.push(".", k)?;
        out.push(f.plan, k)
    }
}
fn number(index: usize, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.unsigned(index as u64 + 1, k)
}
fn definition(
    model: &Model<'_>,
    f: &Factory<'_>,
    i: usize,
    helper: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push(
        if helper {
            "GeneratedHelperDefinitionV1<LwyNominalBindings, "
        } else {
            "GeneratedLeafDefinitionV1<"
        },
        k,
    )?;
    pair(model, f, out, k)?;
    out.push(
        if helper {
            ">(helper: "
        } else {
            ">(operation: "
        },
        k,
    )?;
    number(i, out, k)?;
    if helper {
        out.push(", module: 1, body: ", k)?;
        number(i, out, k)?;
    } else {
        out.push(", body: ", k)?;
        number(i, out, k)?;
        out.push(
            if f.case.is_some() {
                ", role: .caseMake, helpers: ["
            } else {
                ", role: .make, helpers: ["
            },
            k,
        )?;
        number(i, out, k)?;
        out.push("]", k)?;
    }
    out.push(")", k)
}

pub(super) fn source(
    model: &Model<'_>,
    json: bool,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut entries = Vec::new();
    for id in model.ids() {
        k.unit()?;
        if !matches!(id, Id::Graph(_)) || model.canonical(id) != id {
            continue;
        }
        let n = model.get(id, k)?;
        match n.shape {
            Shape::Record { fields, .. } => add(model, n, None, fields, &mut entries, k)?,
            Shape::Enum { cases, .. } => {
                for (i, c) in cases.iter().enumerate() {
                    k.unit()?;
                    if c.constructor_visibility == Visibility::Public {
                        add(model, n, Some(i), Fields::empty(), &mut entries, k)?;
                    }
                }
            }
            Shape::Union { cases, .. } => {
                for (i, c) in cases.iter().enumerate() {
                    k.unit()?;
                    if c.constructor_visibility == Visibility::Public {
                        add(model, n, Some(i), c.fields, &mut entries, k)?;
                    }
                }
            }
            _ => {}
        }
    }
    let count = entries.len();
    let mut current = 0;
    for _ in 0..count {
        k.unit()?;
        if matches!(entries[current].argument, Argument::NominalList { .. }) {
            for _ in current..count {
                k.unit()?;
            }
            entries[current..].rotate_left(1);
        } else {
            current += 1;
        }
    }
    if entries.is_empty() {
        return Ok(());
    }
    out.push("    public struct RegisteredFactories {\n", k)?;
    for f in &entries {
        let start = out.position();
        out.push("        public let ", k)?;
        name("entry", f, out, k)?;
        out.push(": RegisteredLeafV1<", k)?;
        pair(model, f, out, k)?;
        out.push(">\n", k)?;
        marks.declaration(f.node.origin, start, out, k)?;
        let start = out.position();
        // The flat logical compiler entry has no LUnit operand for empty constructors.
        out.push("        public func ", k)?;
        name("call", f, out, k)?;
        out.push("(_ context: borrowing CallContextV1", k)?;
        if f.plan == "patch" {
            out.push(PATCH_PARAMETERS, k)?;
        } else if f.plan != "empty" {
            out.push(", _ value: ", k)?;
            argument(model, f, out, k)?;
        }
        out.push(") throws -> Call<", k)?;
        result(f, out, k)?;
        out.push("> { try ", k)?;
        name("entry", f, out, k)?;
        out.push(".compiler(context", k)?;
        if f.plan == "patch" {
            out.push(", GeneratedHostArguments3V1(count, name, payload)", k)?;
        } else if f.plan != "empty" {
            out.push(", value", k)?;
        }
        out.push(") }\n", k)?;
        marks.declaration(f.node.origin, start, out, k)?;
    }
    out.push("    }\n", k)?;
    out.push("    public static func bindRegisteredFactories(original: GeneratedOriginalOwnersV1, collections: CoreCollections, json: CoreJson, limits: GeneratedBindingLimitsV1, independentlyExpected: GeneratedModuleExpectationV1) -> Call<Result<GeneratedHostModuleV1<RegisteredFactories>, GeneratedBindErrorV1>> {\n        bindGeneratedHostModuleV1(original: original, limits: limits, independentlyExpected: independentlyExpected) { binder in\n            let definitions = try binder.nominals(collections: collections, json: json) { r in\n                try LwyNominalBindings(registry: r, collections: collections", k)?;
    if json {
        out.push(", json: json", k)?;
    }
    out.push(", ownsRegistry: false)\n            }\n            let slot = try binder.module(1, definitions: definitions)\n", k)?;
    for (i, f) in entries.iter().enumerate() {
        let start = out.position();
        if f.plan == "patch" {
            out.push("            let ", k)?;
            name("arguments", f, out, k)?;
            out.push(" = try binder.product3(.uint64, binder.presenceNullableStringArgument(definitions.", k)?;
            members::name("a", f.node.id, f.case, 1, out, k)?;
            out.push("), binder.presenceJsonArgument(definitions.", k)?;
            members::name("a", f.node.id, f.case, 2, out, k)?;
            out.push("))\n", k)?;
        }
        if let Argument::NominalList { element, .. } = f.argument {
            out.push("            let ", k)?;
            name("arguments", f, out, k)?;
            out.push(" = try binder.nominalListArgument(definitions.", k)?;
            name("a", f, out, k)?;
            out.push(", element: definitions.", k)?;
            token("witness", element, out, k)?;
            out.push("())\n", k)?;
        }
        out.push("            let ", k)?;
        name("plan", f, out, k)?;
        out.push(": GeneratedResultPlanV1<", k)?;
        result(f, out, k)?;
        out.push(
            "> = try binder.nominalResult(slot, witness: definitions.",
            k,
        )?;
        token("witness", f.node.id, out, k)?;
        out.push("(), borrowRoot: { owner, value in\n                let candidate = copy value\n                guard candidate.owner === owner else { throw GeneratedBindErrorV1.mismatch }\n                return candidate.root\n            }, wrapOwned: { owner, root in\n                let alias = copy root\n                return ", k)?;
        result(f, out, k)?;
        out.push("(owner, alias)\n            })\n            let ", k)?;
        name("entry", f, out, k)?;
        out.push(" = try binder.leaf(", k)?;
        definition(model, f, i, false, out, k)?;
        out.push(", argumentPlan: ", k)?;
        argument_plan(f, out, k)?;
        out.push(", resultPlan: ", k)?;
        name("plan", f, out, k)?;
        out.push(
            ") { scope in\n                let port = try scope.use(slot, definition: ",
            k,
        )?;
        definition(model, f, i, true, out, k)?;
        out.push(", argumentPlan: ", k)?;
        argument_plan(f, out, k)?;
        out.push(", resultPlan: ", k)?;
        name("plan", f, out, k)?;
        out.push(") { owner, arguments in try owner.", k)?;
        name("make", f, out, k)?;
        out.push(
            if f.plan == "patch" {
                "(arguments.first, arguments.second, arguments.third) }\n"
            } else if f.plan == "empty" {
                "() }\n"
            } else {
                "(arguments) }\n"
            },
            k,
        )?;
        out.push("                let helper: (borrowing CallContextV1", k)?;
        if f.plan == "patch" {
            out.push(PATCH_TYPES, k)?;
        } else if f.plan != "empty" {
            out.push(", ", k)?;
            argument(model, f, out, k)?;
        }
        out.push(") throws -> Call<", k)?;
        result(f, out, k)?;
        if f.plan == "patch" {
            out.push("> = { context, count, name, payload in try port.call(context, GeneratedHostArguments3V1(count, name, payload)) }\n                let body: (borrowing CallContextV1", k)?;
            out.push(PATCH_TYPES, k)?;
            out.push(") throws -> Call<", k)?;
            result(f, out, k)?;
            out.push("> = { context, count, name, payload in try helper(context, count, name, payload) }\n                return try scope.implement { context, arguments in try body(context, arguments.first, arguments.second, arguments.third) }\n            }\n", k)?;
        } else if f.plan == "list" {
            out.push(
                "> = port.call\n                let body: (borrowing CallContextV1, ",
                k,
            )?;
            argument(model, f, out, k)?;
            out.push(") throws -> Call<", k)?;
            result(f, out, k)?;
            out.push("> = { context, arguments in try helper(context, arguments) }\n                return try scope.implement(body)\n            }\n", k)?;
        } else {
            out.push(
                "> = port.call\n                return try scope.implement { context",
                k,
            )?;
            if f.plan != "empty" {
                out.push(", arguments", k)?;
            }
            out.push(" in try helper(context", k)?;
            if f.plan != "empty" {
                out.push(", arguments", k)?;
            }
            out.push(") }\n            }\n", k)?;
        }
        marks.glue(f.node.origin, start, out, k)?;
    }
    out.push("            return RegisteredFactories(", k)?;
    for (i, f) in entries.iter().enumerate() {
        if i != 0 {
            out.push(", ", k)?;
        }
        name("entry", f, out, k)?;
        out.push(": ", k)?;
        name("entry", f, out, k)?;
    }
    out.push(")\n        }\n    }\n", k)
}
