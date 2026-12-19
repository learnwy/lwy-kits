//! Single full reversible symbol allocator; no hash, ordinal or truncation fallback.
use super::super::*;
use crate::semantic::{
    graph::OriginId,
    render_control::*,
    request::TypeEmissionRequest,
    target_resource::{SourceTargetWorkV1, TargetResourceReadErrorV1 as R, wire::closed_wire::*},
    target_types::*,
};
use TargetBindingReadErrorV1 as E;
/// Actual already-selected target location and profile length ceilings.
pub struct BindingSymbolLocationV1<'a> {
    /// Exact pre-emission package/interface identity.
    pub package: &'a NativePackageRef,
    /// Actual transformed target module tokens.
    pub module: &'a [String],
    /// Actual target callable kind.
    pub kind: TargetSymbolKindV1,
    /// Actual profile identifier ceiling, in bytes.
    pub token_limit: u32,
    /// Actual profile complete qualified-name ceiling, in bytes.
    pub qualified_limit: u64,
}
/// Actual returned primary and ordered role symbols.
pub struct TargetBindingSymbolsV1 {
    /// Primary entry, Call or Begin according to convention.
    pub primary: TargetSymbol,
    /// Complete ordered Call or Begin/Resume/Cancel/Ack targets.
    pub roles: Vec<(BindingRoleKindV1, TargetSymbol)>,
}
pub(in crate::semantic::target_binding_plan) fn stem(
    leaf: &str,
    key: &ConcreteBindingKeyV1,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    if leaf.is_empty() {
        return Err(E::IdentityMismatch);
    }
    let key = super::key::canonical(key, k)?;
    stem_canonical(leaf, key.get(), k)
}
pub(in crate::semantic::target_binding_plan) fn stem_canonical(
    leaf: &str,
    key: &ConcreteBindingKeyV1,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let bytes = k.key(key)?;
    let length = 7u64
        .checked_add((leaf.len() as u64).checked_mul(2).ok_or(R::Limit)?)
        .and_then(|n| n.checked_add(2))
        .and_then(|n| n.checked_add((bytes.len() as u64).checked_mul(2)?))
        .ok_or(R::Limit)?;
    let mut buffer = k.buffer(length).map_err(|_| R::Limit)?;
    k.append(&mut buffer, b"lwy_v1_").map_err(|_| R::Limit)?;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for byte in leaf.bytes() {
        k.unit()?;
        k.append(
            &mut buffer,
            &[HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]],
        )
        .map_err(|_| R::Limit)?;
    }
    k.append(&mut buffer, b"_i").map_err(|_| R::Limit)?;
    for byte in bytes {
        k.unit()?;
        k.append(
            &mut buffer,
            &[HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]],
        )
        .map_err(|_| R::Limit)?;
    }
    String::from_utf8(k.finish(buffer).map_err(|_| R::Limit)?).map_err(|_| R::Encoding.into())
}
pub(in crate::semantic::target_binding_plan) fn role_suffix(
    role: BindingRoleKindV1,
) -> &'static str {
    match role {
        BindingRoleKindV1::Call => "",
        BindingRoleKindV1::Begin => "_begin",
        BindingRoleKindV1::Resume => "_resume",
        BindingRoleKindV1::Cancel => "_cancel",
        BindingRoleKindV1::Ack => "_ack",
    }
}
pub(in crate::semantic::target_binding_plan) fn roles(
    convention: TargetConventionV1,
) -> &'static [BindingRoleKindV1] {
    use BindingRoleKindV1::*;
    if convention == TargetConventionV1::Leaf {
        &[Call]
    } else {
        &[Begin, Resume, Cancel, Ack]
    }
}
pub(in crate::semantic::target_binding_plan) fn token(
    stem: &str,
    role: BindingRoleKindV1,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let suffix = role_suffix(role);
    let len = stem.len().checked_add(suffix.len()).ok_or(R::Limit)?;
    let mut b = k.buffer(len as u64).map_err(|_| R::Limit)?;
    k.append(&mut b, stem.as_bytes()).map_err(|_| R::Limit)?;
    k.append(&mut b, suffix.as_bytes()).map_err(|_| R::Limit)?;
    String::from_utf8(k.finish(b).map_err(|_| R::Limit)?).map_err(|_| R::Encoding.into())
}
pub(in crate::semantic::target_binding_plan) fn same_namespace(
    package: &NativePackageRef,
    module: &[String],
    other: &BindingOccupiedNameV1,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if !k.equal(package, &other.package)? || module.len() != other.module.len() {
        return Ok(false);
    }
    for (a, b) in module.iter().zip(&other.module) {
        let a = k.path_key(a)?;
        let b = k.path_key(b)?;
        if !k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
            return Ok(false);
        }
    }
    Ok(true)
}
fn copy_module(values: &[String], k: &mut Kernel<'_, '_>) -> Result<Vec<String>, E> {
    k.admit_items(values.len() as u64).map_err(|_| R::Limit)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(values.len())
        .map_err(|_| R::Limit)?;
    for value in values {
        k.unit()?;
        result.push(k.copy(value)?);
    }
    Ok(result)
}
pub(in crate::semantic::target_binding_plan) fn copy_text(
    value: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<String, E> {
    let mut buffer = k.buffer(value.len() as u64).map_err(|_| R::Limit)?;
    k.append(&mut buffer, value.as_bytes())
        .map_err(|_| R::Limit)?;
    String::from_utf8(k.finish(buffer).map_err(|_| R::Limit)?).map_err(|_| R::Encoding.into())
}
/// Return complete symbols after checking actual target/package/profile limits and occupied exports.
#[expect(
    clippy::too_many_arguments,
    reason = "The allocator binds the original owner, exact semantic key, real target location, independent limits and occupied namespace in one call."
)]
pub fn allocate_target_binding_symbols_with_work_v1(
    request: &TypeEmissionRequest,
    leaf: &str,
    key: &ConcreteBindingKeyV1,
    convention: TargetConventionV1,
    location: &BindingSymbolLocationV1<'_>,
    package: &TargetPackagePlanV1,
    occupied: &[BindingOccupiedNameV1],
    origins: &[OriginId],
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<TargetBindingSymbolsV1, SourceTypeRenderErrorV1> {
    let collision = std::cell::Cell::new(None);
    let length_failure = std::cell::Cell::new(None);
    owner.with_wire(
        request,
        |k| {
            if location.token_limit == 0
                || location.qualified_limit == 0
                || package.symbol_limit == 0
            {
                return Err(R::Limit.into());
            }
            if !k.equal(location.package, &package.package)?
                && !k.contains(&package.dependencies, location.package)?
            {
                return Err(R::HelperMismatch.into());
            }
            let stem = stem(leaf, key, k)?;
            let mut result = Vec::new();
            result
                .try_reserve_exact(roles(convention).len())
                .map_err(|_| R::Limit)?;
            for role in roles(convention) {
                let name = token(&stem, *role, k)?;
                let available = location.token_limit.min(package.symbol_limit) as u64;
                let mut qualified = name.len() as u64;
                for part in location.module {
                    k.ident(part)?;
                    qualified = qualified
                        .checked_add(part.len() as u64)
                        .and_then(|n| n.checked_add(1))
                        .ok_or(R::Limit)?;
                }
                if name.len() as u64 > available || qualified > location.qualified_limit {
                    length_failure.set(Some((name.len() as u64, available, qualified, location.qualified_limit)));
                    return Err(R::Limit.into());
                }
                for other in occupied {
                    k.unit()?;
                    if same_namespace(location.package, location.module, other, k)? {
                        let a = k.path_key(&name)?;
                        let b = k.path_key(&other.name)?;
                        if k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
                            collision.set(Some(other.origin));
                            return Err(E::NameCollision);
                        }
                    }
                }
                for export in &request.native_exports {
                    let a=k.path_key(&name)?;let b=k.path_key(&export.name)?;
                    if k.compare_bytes(&a,&b).map_err(|_|R::Limit)?.is_eq(){
                        for node in &request.graph.nodes {k.unit()?;if node.id==export.callable {collision.set(Some(node.origin));break;}}
                        return Err(E::NameCollision);
                    }
                }
                result.push((
                    *role,
                    TargetSymbol {
                        package: k.copy(location.package)?,
                        module: copy_module(location.module, k)?,
                        name,
                        kind: location.kind,
                    },
                ));
            }
            let primary = k.copy(&result.first().ok_or(R::MissingReference)?.1)?;
            Ok(TargetBindingSymbolsV1 {
                primary,
                roles: result,
            })
        },
        |e| {
            let mut error = super::error::diagnostic(e, origins.first().copied(), collision.get().into_iter().collect());
            if let Some((required, available, qualified, qualified_limit)) = length_failure.get() {
                error.diagnostics[0].message = format!("Binding token requires {required} bytes, available {available}; qualified name requires {qualified}, available {qualified_limit}");
            }
            error
        },
    )
}
