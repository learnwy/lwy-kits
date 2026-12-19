//! Ordinary host facade: immutable recipe data, with execution owners passed per call.
use super::*;

pub(super) fn source(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let id = recipe.projection.root;
    let index = recipe.projection.request_index;
    let n = node(request, id, k)?;
    let start = out.position();
    out.push("public struct ", k)?;
    token("LwyCodec", index, None, out, k)?;
    out.push(" {\n    private let worker: ", k)?;
    worker_type(recipe, request, out, k)?;
    out.push("\n    private init(_ worker: ", k)?;
    worker_type(recipe, request, out, k)?;
    out.push(") { self.worker = worker }\n    public static func derive(maxSchemaNodes: UInt32, maxSchemaEdges: UInt64) throws -> Self {\n        let descriptor = try ", k)?;
    token("lwy_codec_schema", index, None, out, k)?;
    out.push("(maxSchemaNodes, maxSchemaEdges)\n", k)?;
    if !root::native(&n.shape) {
        out.push("        let recipe = ", k)?;
        token("LwyCodecRecipe", index, None, out, k)?;
        out.push("()\n", k)?;
    }
    out.push("        let shape: CoreCodecShape<", k)?;
    root::worker_type(request, id, out, k)?;
    out.push("> = ", k)?;
    root::shape(recipe, request, out, k)?;
    out.push("\n        let adopted = try CoreCodecs.withDescriptor(shape, descriptor: descriptor)\n        return Self(try CoreCodecs.derive(adopted, profile: ", k)?;
    out.push(schema::profile(recipe.projection.identity.profile).2, k)?;
    out.push(", identity: ", k)?;
    token("lwy_codec_identity", index, None, out, k)?;
    out.push("(), maxSchemaNodes: maxSchemaNodes, maxSchemaEdges: maxSchemaEdges))\n    }\n    public func schema() -> CoreSchemaDescriptor { worker.schema() }\n    public func version() -> CoreCodecIdentity { worker.version() }\n", k)?;
    encode(recipe, request, false, out, k)?;
    encode(recipe, request, true, out, k)?;
    decode(recipe, request, false, out, k)?;
    decode(recipe, request, true, out, k)?;
    out.push("}\n", k)?;
    marks.glue(n.origin, start, out, k)
}
fn worker_type(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("CoreCodec<", k)?;
    root::worker_type(request, recipe.projection.root, out, k)?;
    out.push(", ", k)?;
    out.push(schema::profile(recipe.projection.identity.profile).1, k)?;
    out.push(">", k)
}
fn owner(bridge: bool, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    if bridge {
        out.push(", collections: CoreCollections", k)?;
    }
    Ok(())
}
fn encode(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    binary: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let id = recipe.projection.root;
    let n = node(request, id, k)?;
    let bridge = root::bridge(&n.shape);
    out.push(
        if binary {
            "    public func encode(using json: CoreJson"
        } else {
            "    public func toJson(using json: CoreJson"
        },
        k,
    )?;
    owner(bridge, out, k)?;
    out.push(", _ value: ", k)?;
    representation::image(request, id, out, k)?;
    out.push(
        if binary {
            ", limits: CoreEncodeLimits) throws -> LBytes {\n"
        } else {
            ") throws -> LJson {\n"
        },
        k,
    )?;
    if bridge {
        root::pack(&n.shape, out, k)?;
    }
    out.push(
        if binary {
            "        return try worker.encode(using: json, "
        } else {
            "        return try worker.toJson(using: json, "
        },
        k,
    )?;
    out.push(if bridge { "item" } else { "value" }, k)?;
    if binary {
        out.push(", limits: limits", k)?;
    }
    out.push(")\n    }\n", k)
}
fn decode(
    recipe: &Recipe,
    request: &TypeEmissionRequest,
    binary: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let id = recipe.projection.root;
    let bridge = root::bridge(&node(request, id, k)?.shape);
    out.push(
        if binary {
            "    public func decode(using json: CoreJson"
        } else {
            "    public func fromJson(using json: CoreJson"
        },
        k,
    )?;
    owner(bridge, out, k)?;
    out.push(
        if binary {
            ", _ bytes: LBytes, limits: CoreDecodeLimits) throws -> "
        } else {
            ", _ value: LJson) throws -> "
        },
        k,
    )?;
    representation::image(request, id, out, k)?;
    out.push(" {\n", k)?;
    out.push(
        if bridge {
            "        let item = try "
        } else {
            "        return try "
        },
        k,
    )?;
    out.push(
        if binary {
            "worker.decode(using: json, bytes, limits: limits)\n"
        } else {
            "worker.fromJson(using: json, value)\n"
        },
        k,
    )?;
    if bridge {
        root::unpack(request, id, out, k)?;
    }
    out.push("    }\n", k)
}
