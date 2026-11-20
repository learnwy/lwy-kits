use super::compare;
use crate::semantic::target_binding_plan::generated_body::*;
use crate::semantic::target_binding_plan::{TargetBindingInputsV1, TargetBindingReadErrorV1 as E};
use crate::semantic::target_resource::wire::closed_wire::*;
use crate::semantic::{request::*, symbol::*, target_resource::*, target_types::*};
use TargetResourceReadErrorV1 as R;

pub(in crate::semantic::target_binding_plan) fn revision(
    value: &crate::semantic::graph::Revision,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if value.major == 0 || value.component.is_empty() || value.content.0.len() != 64 {
        return Err(R::HelperMismatch.into());
    }
    for byte in value.component.bytes() {
        k.unit()?;
        if !byte.is_ascii_alphanumeric() && !b"._-/:@".contains(&byte) {
            return Err(R::HelperMismatch.into());
        }
    }
    for byte in value.content.0.bytes() {
        k.unit()?;
        if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
            return Err(R::HelperMismatch.into());
        }
    }
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn declaration(
    value: &GeneratedBodyDeclarationV1,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !k.equal(&value.target.package, &inputs.package.package)?
        || !compare::path(&value.target.module, &value.emitted.module, k)?
        || !crate::semantic::target_binding_plan::syntax::same(
            &value.target.name,
            &value.emitted.name,
            k,
        )?
    {
        return Err(R::SymbolMismatch.into());
    }
    k.ident(&value.target.name)?;
    for token in &value.target.module {
        k.ident(token)?;
    }
    let resource = inputs.resource.admitted_data();
    let file = k
        .find(&resource.artifacts, &value.emitted.artifact, |f| &f.path)?
        .ok_or(R::Integrity)?;
    if !matches!(file.kind, ArtifactKind::TargetSource | ArtifactKind::Header)
        || !k.contains(&file.origin_ids, &value.origin)?
        || k.find(&resource.origins.entries, &value.origin, |o| &o.id)?
            .is_none()
    {
        return Err(R::SymbolMismatch.into());
    }
    crate::semantic::target_binding_plan::associations::artifact(file, inputs, k)?;
    let bytes = inputs.artifacts.get(&file.path).ok_or(R::Integrity)?;
    if value.span.start >= value.span.end || value.span.end > bytes.len() as u64 {
        return Err(R::SymbolMismatch.into());
    }
    utf8(bytes, k)?;
    for boundary in [value.span.start, value.span.end] {
        k.unit()?;
        if bytes
            .get(boundary as usize)
            .is_some_and(|b| b & 0xc0 == 0x80)
        {
            return Err(R::SymbolMismatch.into());
        }
    }
    let mut mapped = false;
    for map in &resource.origins.mappings {
        k.unit()?;
        if crate::semantic::target_binding_plan::syntax::same(&map.artifact, &file.path, k)?
            && k.equal(&map.artifact_content, &file.content)?
            && map.generated.start <= value.span.start
            && map.generated.end >= value.span.end
            && matches!(
                map.role,
                MappingRole::Declaration | MappingRole::GeneratedGlue
            )
            && k.contains(&map.origins, &value.origin)?
        {
            mapped = true;
        }
    }
    if !mapped {
        return Err(R::SymbolMismatch.into());
    }
    if let Some(bound) = k.find(&resource.symbol_bindings, &value.emitted, |s| &s.target)? {
        if bound.declaration_start != value.span.start
            || bound.declaration_end != value.span.end
            || bound.origin != value.origin
        {
            return Err(R::SymbolMismatch.into());
        }
    }
    Ok(())
}
fn utf8(bytes: &[u8], k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let mut at = 0;
    while at < bytes.len() {
        k.unit()?;
        let width = match bytes[at] {
            0..=0x7f => 1,
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => return Err(R::Integrity.into()),
        };
        let end = at.checked_add(width).ok_or(R::Limit)?;
        let part = bytes.get(at..end).ok_or(R::Integrity)?;
        for _ in part {
            k.unit()?;
        }
        if std::str::from_utf8(part).is_err() {
            return Err(R::Integrity.into());
        }
        at = end;
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn member(
    path: &[String],
    limits: crate::semantic::target_binding_plan::BindingNameLimitsV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if path.is_empty() {
        return Err(R::SymbolMismatch.into());
    }
    let mut length = 0u64;
    for token in path {
        k.ident(token)?;
        if token.len() as u64 > u64::from(limits.token) {
            return Err(R::Limit.into());
        }
        length = length
            .checked_add(token.len() as u64)
            .and_then(|v| v.checked_add(1))
            .ok_or(R::Limit)?;
    }
    if length - 1 > limits.qualified {
        return Err(R::Limit.into());
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn same_namespace(
    a: &TargetSymbol,
    b: &TargetSymbol,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    same_parts(a, &b.package, &b.module, &b.name, k)
}
pub(in crate::semantic::target_binding_plan) fn same_parts(
    a: &TargetSymbol,
    package: &NativePackageRef,
    module: &[String],
    name: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if !k.equal(&a.package, package)? || a.module.len() != module.len() {
        return Ok(false);
    }
    for (a, b) in a
        .module
        .iter()
        .map(String::as_str)
        .chain(std::iter::once(a.name.as_str()))
        .zip(
            module
                .iter()
                .map(String::as_str)
                .chain(std::iter::once(name)),
        )
    {
        let a = k.path_key(a)?;
        let b = k.path_key(b)?;
        if !k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(in crate::semantic::target_binding_plan) fn namespace(
    value: &GeneratedBodyDeclarationV1,
    inputs: &TargetBindingInputsV1<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let mut length = value.target.name.len() as u64;
    if length > u64::from(inputs.name_limits.token.min(inputs.package.symbol_limit))
        || value.emitted.artifact.len() as u64 > inputs.name_limits.path
    {
        return Err(R::Limit.into());
    }
    for token in &value.target.module {
        k.unit()?;
        length = length
            .checked_add(token.len() as u64)
            .and_then(|v| v.checked_add(1))
            .ok_or(R::Limit)?;
    }
    if length > inputs.name_limits.qualified {
        return Err(R::Limit.into());
    }
    for occupied in inputs.occupied {
        k.unit()?;
        if same_parts(
            &value.target,
            &occupied.package,
            &occupied.module,
            &occupied.name,
            k,
        )? {
            return Err(E::NameCollision);
        }
    }
    let resource = inputs.resource.admitted_data();
    for bound in &resource.symbol_bindings {
        k.unit()?;
        if same_parts(
            &value.target,
            &inputs.package.package,
            &bound.target.module,
            &bound.target.name,
            k,
        )? && !k.equal(&value.emitted, &bound.target)?
        {
            return Err(E::NameCollision);
        }
    }
    for export in &resource.request.native_exports {
        k.unit()?;
        let a = k.path_key(&value.target.name)?;
        let b = k.path_key(&export.name)?;
        if k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
            return Err(E::NameCollision);
        }
    }
    Ok(())
}
pub(in crate::semantic::target_binding_plan) fn same_member(
    a: &[String],
    b: &[String],
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (a, b) in a.iter().zip(b) {
        let a = k.path_key(a)?;
        let b = k.path_key(b)?;
        if !k.compare_bytes(&a, &b).map_err(|_| R::Limit)?.is_eq() {
            return Ok(false);
        }
    }
    Ok(true)
}
