//! Ordinary type names use the admitted logical type order, never graph-ID ranks.
use crate::semantic::{
    graph::*,
    render_control::SourceTypeRenderErrorV1,
    target_binding_plan::{PreparedTargetBindingV1, TargetBindingPreInputsV1},
    target_resource::SourceTargetWorkV1,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::TargetTypeRefV1,
    validate::{RenderDiagnostic, RenderRejectCode, RenderRejected, Severity, ValidationIssue},
};
pub(in crate::semantic::render::typescript) struct GraphName {
    pub id: TypeId,
    pub local: String,
    pub module: Vec<String>,
    pub artifact: String,
    #[cfg(test)]
    pub origin: OriginId,
}
fn reject(error: E) -> RenderRejected {
    RenderRejected {
        code: match error {
            E::Limit => RenderRejectCode::Limit,
            E::DuplicateKey | E::SymbolMismatch => RenderRejectCode::NameCollision,
            E::MissingReference => RenderRejectCode::GraphInvalid,
            _ => RenderRejectCode::ContractMismatch,
        },
        issue: ValidationIssue::Name,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn append(
    output: &mut String,
    part: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let next = output.len().checked_add(part.len()).ok_or(E::Limit)?;
    if next as u64 > k.byte_limit() {
        return Err(E::Limit);
    }
    k.admit_items(next as u64).map_err(|_| E::Limit)?;
    if next > output.capacity() {
        for _ in output.bytes() {
            k.unit()?;
        }
        output
            .try_reserve_exact(next - output.len())
            .map_err(|_| E::Limit)?;
    }
    for scalar in part.chars() {
        k.unit()?;
        for _ in 0..scalar.len_utf8() {
            k.unit()?;
        }
        output.push(scalar);
    }
    Ok(())
}
fn rank(output: &mut String, value: usize, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    let mut value = u64::try_from(value).map_err(|_| E::Limit)?;
    loop {
        k.unit()?;
        at -= 1;
        digits[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for byte in &digits[at..] {
        k.unit()?;
        if output.len() == output.capacity() {
            for _ in output.bytes() {
                k.unit()?;
            }
        }
        output.try_reserve_exact(1).map_err(|_| E::Limit)?;
        output.push(char::from(*byte));
    }
    Ok(())
}
fn same_module(a: &[String], b: &[String], k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        let a = k.path_key(a)?;
        let b = k.path_key(b)?;
        if !k.compare_bytes(&a, &b).map_err(|_| E::Limit)?.is_eq() {
            return Ok(false);
        }
    }
    Ok(true)
}
/// Bound type planning uses the real logical source map supplied independently
/// to preparation. Graph renumbering leaves that canonical source order unchanged.
pub(in crate::semantic::render::typescript) fn graph_names(
    prepared: &PreparedTargetBindingV1<'_>,
    facts: &TargetBindingPreInputsV1<'_>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<Vec<GraphName>, SourceTypeRenderErrorV1> {
    let view = prepared.read_with_work(owner)?;
    view.types.with_checked_metadata(
        owner,
        |request, _, _, k| {
            let order = k.order(facts.types, |t| t.source)?;
            k.admit_items(request.graph.nodes.len() as u64)
                .map_err(|_| E::Limit)?;
            let mut output: Vec<GraphName> = Vec::new();
            output
                .try_reserve_exact(request.graph.nodes.len())
                .map_err(|_| E::Limit)?;
            for node in &request.graph.nodes {
                k.unit()?;
                let reference = TargetTypeRefV1::Graph(node.id);
                let mut position = None;
                for (rank, index) in order.iter().enumerate() {
                    k.unit()?;
                    if k.equal(&reference, facts.types[*index].target)? {
                        if position.is_some() {
                            return Err(E::DuplicateKey);
                        }
                        position = Some(rank);
                    }
                }
                let position = position.ok_or(E::MissingReference)?;
                let declaration = node.shape.identity().map(|identity| &identity.declaration);
                let declaration = if let TypeShape::Resource(symbol) = &node.shape {
                    Some(symbol)
                } else {
                    declaration
                };
                let mut local = String::new();
                append(&mut local, "L", k)?;
                if let Some(declaration) = declaration {
                    for part in &declaration.declaration_path {
                        k.ident(part)?;
                        append(&mut local, part, k)?;
                        append(&mut local, "_", k)?;
                    }
                } else {
                    append(&mut local, "Type_", k)?;
                }
                append(&mut local, "S", k)?;
                rank(&mut local, position, k)?;
                if local.len() as u64
                    > u64::from(facts.package.symbol_limit).min(u64::from(facts.name_limits.token))
                {
                    return Err(E::Limit);
                }
                k.admit_items(1).map_err(|_| E::Limit)?;
                let mut module = Vec::new();
                module.try_reserve_exact(1).map_err(|_| E::Limit)?;
                let mut token = String::new();
                append(&mut token, "types", k)?;
                module.push(token);
                let mut artifact = String::new();
                append(&mut artifact, "types.ts", k)?;
                if let Some(declaration) = declaration {
                    let selected = k
                        .find(&request.module_names, &declaration.module, |m| &m.module)?
                        .ok_or(E::MissingReference)?;
                    module = k.copy(&selected.target)?;
                    let root = k
                        .find(&facts.package.module_roots, &declaration.module, |r| {
                            &r.module
                        })?
                        .ok_or(E::MissingReference)?;
                    k.path(&root.path)?;
                    artifact = k.copy(&root.path)?;
                    let suffix = artifact
                        .as_bytes()
                        .get(artifact.len().saturating_sub(3)..)
                        .unwrap_or_default();
                    if !k
                        .compare_bytes(suffix, b".ts")
                        .map_err(|_| E::Limit)?
                        .is_eq()
                    {
                        append(&mut artifact, "/types.ts", k)?;
                    }
                }
                k.path(&artifact)?;
                if artifact.len() as u64 > facts.name_limits.path {
                    return Err(E::Limit);
                }
                let mut qualified = local.len() as u64;
                for token in &module {
                    k.ident(token)?;
                    qualified = qualified
                        .checked_add(token.len() as u64 + 1)
                        .ok_or(E::Limit)?;
                }
                if qualified > facts.name_limits.qualified {
                    return Err(E::Limit);
                }
                let folded = k.path_key(&local)?;
                for prior in &output {
                    k.unit()?;
                    if same_module(&prior.module, &module, k)? {
                        let old = k.path_key(&prior.local)?;
                        if k.compare_bytes(&old, &folded)
                            .map_err(|_| E::Limit)?
                            .is_eq()
                        {
                            return Err(E::SymbolMismatch);
                        }
                    }
                    let a = k.path_key(&artifact)?;
                    let b = k.path_key(&prior.artifact)?;
                    if k.compare_bytes(&a, &b).map_err(|_| E::Limit)?.is_eq()
                        && !k.equal(&artifact, &prior.artifact)?
                    {
                        return Err(E::SymbolMismatch);
                    }
                }
                for occupied in facts.occupied {
                    k.unit()?;
                    if k.equal(&occupied.package, &facts.package.package)?
                        && same_module(&occupied.module, &module, k)?
                    {
                        let name = k.path_key(&occupied.name)?;
                        if k.compare_bytes(&name, &folded)
                            .map_err(|_| E::Limit)?
                            .is_eq()
                        {
                            return Err(E::SymbolMismatch);
                        }
                    }
                }
                for instance in &view.plan.instances {
                    for role in &instance.roles {
                        k.unit()?;
                        if k.equal(&role.target.package, &facts.package.package)?
                            && same_module(&role.target.module, &module, k)?
                        {
                            let name = k.path_key(&role.target.name)?;
                            if k.compare_bytes(&name, &folded)
                                .map_err(|_| E::Limit)?
                                .is_eq()
                            {
                                return Err(E::SymbolMismatch);
                            }
                        }
                    }
                    if let Some(control) = &instance.control {
                        for ty in &control.types {
                            k.unit()?;
                            if k.equal(&ty.target.package, &facts.package.package)?
                                && same_module(&ty.target.module, &module, k)?
                            {
                                let name = k.path_key(&ty.target.name)?;
                                if k.compare_bytes(&name, &folded)
                                    .map_err(|_| E::Limit)?
                                    .is_eq()
                                {
                                    return Err(E::SymbolMismatch);
                                }
                            }
                        }
                    }
                }
                output.push(GraphName {
                    id: node.id,
                    local,
                    module,
                    artifact,
                    #[cfg(test)]
                    origin: node.origin,
                });
            }
            Ok(output)
        },
        |e| {
            let mut error = reject(e);
            error.diagnostics.push(RenderDiagnostic {
                code: "render.typescript.names".into(),
                severity: Severity::Error,
                message: "TypeScript type namespace rejected".into(),
                origin: None,
                related: vec![],
            });
            error
        },
    )
}

/// Metered text construction shared by this target's module/package planners.
pub(in crate::semantic::render::typescript) fn own_text(
    value: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let mut output = String::new();
    append(&mut output, value, k)?;
    Ok(output)
}
pub(in crate::semantic::render::typescript) fn indexed(
    prefix: &str,
    position: usize,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let mut output = own_text(prefix, k)?;
    rank(&mut output, position, k)?;
    Ok(output)
}
