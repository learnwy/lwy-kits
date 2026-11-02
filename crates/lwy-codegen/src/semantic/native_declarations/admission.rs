//! Independent package expectations and typed catalogue admission.
use super::{ids::*, model::*, wire};
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    target_resource::{SourceTargetWorkV1, WorkIdentity},
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
use CNativeDeclarationErrorV1 as E;
/// Immutable structural native declarations. The borrowed expectation stays immutable.
pub struct CNativeDeclarationsV1<'a> {
    pub(super) resource: wire::Resource,
    pub(super) expected: &'a CNativeExpectedV1,
    pub(super) identity: WorkIdentity,
}
pub(in crate::semantic) fn mapped(error: SourceTypeRenderErrorV1) -> E {
    match error {
        SourceTypeRenderErrorV1::Cancelled => E::Cancelled,
        SourceTypeRenderErrorV1::Invalidated => E::Invalidated,
        SourceTypeRenderErrorV1::Rejected(r) if r.code == RenderRejectCode::Limit => E::Limit,
        _ => E::SourceAssociationMismatch,
    }
}
pub(in crate::semantic) fn unit(w: &mut SourceTargetWorkV1<'_, '_>) -> Result<(), E> {
    w.unit().map_err(mapped)
}
pub(in crate::semantic) fn rejection() -> RenderRejected {
    crate::semantic::validate::reject(
        RenderRejectCode::ContractMismatch,
        ValidationIssue::Helper,
        None,
    )
}
pub(in crate::semantic) fn wire_rejection(
    error: crate::semantic::target_resource::TargetResourceReadErrorV1,
) -> RenderRejected {
    if error == crate::semantic::target_resource::TargetResourceReadErrorV1::Limit {
        crate::semantic::validate::reject(RenderRejectCode::Limit, ValidationIssue::Steps, None)
    } else {
        rejection()
    }
}
pub(in crate::semantic) fn same(
    w: &mut SourceTargetWorkV1<'_, '_>,
    a: &[u8],
    b: &[u8],
    error: E,
) -> Result<(), E> {
    if w.compare_bytes(a, b).map_err(mapped)?.is_eq() {
        Ok(())
    } else {
        Err(error)
    }
}
pub(in crate::semantic) fn validate_digest(
    s: &str,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    if s.len() != 64 {
        return Err(E::Malformed);
    }
    for b in s.bytes() {
        unit(w)?;
        if !(b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return Err(E::Malformed);
        }
    }
    Ok(())
}
pub(super) fn version(s: &str, w: &mut SourceTargetWorkV1<'_, '_>) -> Result<(), E> {
    let mut parts = 0;
    for p in s.split('.') {
        parts += 1;
        if p.is_empty() || (p.len() > 1 && p.starts_with('0')) {
            return Err(E::PackageMismatch);
        }
        let mut n = 0u32;
        for b in p.bytes() {
            unit(w)?;
            if !b.is_ascii_digit() {
                return Err(E::PackageMismatch);
            }
            n = n
                .checked_mul(10)
                .and_then(|n| n.checked_add(u32::from(b - b'0')))
                .ok_or(E::PackageMismatch)?;
        }
    }
    if parts == 3 {
        Ok(())
    } else {
        Err(E::PackageMismatch)
    }
}
pub(super) fn set<T, I: Copy + Eq>(
    rows: &[T],
    all: &[I],
    id: impl Fn(&T) -> I,
    spell: impl Fn(I) -> &'static str,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    let mut previous = None;
    for row in rows {
        unit(w)?;
        let current = spell(id(row));
        if let Some(p) = previous {
            match w.compare_bytes(p, current.as_bytes()).map_err(mapped)? {
                std::cmp::Ordering::Equal => return Err(E::Duplicate),
                std::cmp::Ordering::Greater => return Err(E::NonCanonical),
                _ => {}
            }
        }
        previous = Some(current.as_bytes());
    }
    if rows.len() != all.len() {
        return Err(E::MissingDeclaration);
    }
    for want in all {
        let mut found = false;
        for row in rows {
            unit(w)?;
            found |= id(row) == *want;
        }
        if !found {
            return Err(E::MissingDeclaration);
        }
    }
    Ok(())
}
fn package(p: &CNativePackageBindingV1, w: &mut SourceTargetWorkV1<'_, '_>) -> Result<(), E> {
    version(&p.package_version, w)?;
    if p.catalogue_revision != 1 {
        return Err(E::UnknownCatalogue);
    }
    for d in [
        &p.build.app_source,
        &p.build.package_payload,
        &p.build.toolchain,
        &p.build.sdk_crt,
        &p.build.abi_flags,
        &p.build.profile,
    ] {
        validate_digest(&d.0, w)?;
    }
    if p.artifacts.len() != HeaderId::ALL.len() + 5 {
        return Err(E::PackageMismatch);
    }
    let roles = std::iter::once(CNativeArtifactRoleV1::Resource)
        .chain(
            HeaderId::ALL
                .iter()
                .map(|h| CNativeArtifactRoleV1::Header(*h)),
        )
        .chain([
            CNativeArtifactRoleV1::CoreArchive,
            CNativeArtifactRoleV1::PackageConfig,
            CNativeArtifactRoleV1::PackageTargets,
            CNativeArtifactRoleV1::PackageVersionConfig,
        ]);
    for (a, role) in p.artifacts.iter().zip(roles) {
        unit(w)?;
        validate_digest(&a.content.0, w)?;
        if a.role != role || a.bytes == 0 {
            return Err(E::PackageMismatch);
        }
    }
    Ok(())
}
fn association(
    actual: &CNativePackageBindingV1,
    original: &CNativePackageBindingV1,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    package(actual, w)?;
    package(original, w)?;
    same(
        w,
        actual.package_version.as_bytes(),
        original.package_version.as_bytes(),
        E::PackageMismatch,
    )?;
    for (a, b) in actual.artifacts.iter().zip(&original.artifacts) {
        unit(w)?;
        if a.bytes != b.bytes || a.role != b.role {
            return Err(E::PackageMismatch);
        }
        same(
            w,
            a.content.0.as_bytes(),
            b.content.0.as_bytes(),
            E::PackageMismatch,
        )?;
    }
    for (a, b) in [
        (&actual.build.app_source, &original.build.app_source),
        (
            &actual.build.package_payload,
            &original.build.package_payload,
        ),
        (&actual.build.toolchain, &original.build.toolchain),
        (&actual.build.sdk_crt, &original.build.sdk_crt),
        (&actual.build.abi_flags, &original.build.abi_flags),
        (&actual.build.profile, &original.build.profile),
    ] {
        same(w, a.0.as_bytes(), b.0.as_bytes(), E::ProfileMismatch)?;
    }
    unit(w)?;
    if actual.build.lane != original.build.lane {
        return Err(E::ProfileMismatch);
    }
    let request = w.request();
    let equal = w
        .with_wire(
            request,
            |k| k.equal(&actual.build.abi, &original.build.abi),
            wire_rejection,
        )
        .map_err(mapped)?;
    if !equal {
        return Err(E::ProfileMismatch);
    }
    Ok(())
}
fn bytes_lock(
    bytes: &[u8],
    role: CNativeArtifactRoleV1,
    package: &CNativePackageBindingV1,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    let mut lock = None;
    for a in &package.artifacts {
        unit(w)?;
        if a.role == role {
            lock = Some(a);
            break;
        }
    }
    let lock = lock.ok_or(E::PackageMismatch)?;
    if bytes.len() as u64 != lock.bytes {
        return Err(E::PackageMismatch);
    }
    let actual = w.digest(bytes).map_err(mapped)?;
    same(
        w,
        actual.0.as_bytes(),
        lock.content.0.as_bytes(),
        if matches!(role, CNativeArtifactRoleV1::Header(_)) {
            E::HeaderMismatch
        } else {
            E::PackageMismatch
        },
    )
}
/// Admit real bytes against original independent native/package/live expectations.
/// This does no I/O, native execution or source authentication.
pub fn read_c_native_declarations_v1<'a>(
    candidate: CNativeCandidateV1<'_>,
    expected: &'a CNativeExpectedV1,
    requirements: &CNativeSelectionRequirementsV1,
    original_work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CNativeDeclarationsV1<'a>, E> {
    let result = read_inner(candidate, expected, requirements, original_work);
    original_work.poll().map_err(mapped)?;
    result
}
fn read_inner<'a>(
    candidate: CNativeCandidateV1<'_>,
    expected: &'a CNativeExpectedV1,
    requirements: &CNativeSelectionRequirementsV1,
    original_work: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<CNativeDeclarationsV1<'a>, E> {
    original_work.poll().map_err(mapped)?;
    if candidate.resource_bytes.len() as u64 > original_work.request().limits.artifact_bytes {
        return Err(E::Limit);
    }
    super::selection::requirements(requirements, expected, original_work)?;
    let resource = wire::parse(candidate.resource_bytes, original_work)?;
    association(candidate.actual, &expected.original, original_work)?;
    same(
        original_work,
        resource.version.as_bytes(),
        expected.original.package_version.as_bytes(),
        E::PackageMismatch,
    )?;
    bytes_lock(
        candidate.resource_bytes,
        CNativeArtifactRoleV1::Resource,
        &expected.original,
        original_work,
    )?;
    if candidate.headers.len() != HeaderId::ALL.len() {
        return Err(E::HeaderMismatch);
    }
    let total = candidate
        .headers
        .iter()
        .try_fold(0usize, |n, h| n.checked_add(h.bytes.len()))
        .ok_or(E::Limit)?;
    if total > 4_194_304 {
        return Err(E::Limit);
    }
    for ((h, want), (rid, digest)) in candidate
        .headers
        .iter()
        .zip(HeaderId::ALL)
        .zip(&resource.headers)
    {
        unit(original_work)?;
        if h.id != *want || h.id != *rid {
            return Err(E::HeaderMismatch);
        }
        bytes_lock(
            h.bytes,
            CNativeArtifactRoleV1::Header(h.id),
            &expected.original,
            original_work,
        )?;
        let lock = expected
            .original
            .artifacts
            .iter()
            .find(|a| a.role == CNativeArtifactRoleV1::Header(h.id))
            .ok_or(E::HeaderMismatch)?;
        same(
            original_work,
            digest.0.as_bytes(),
            lock.content.0.as_bytes(),
            E::HeaderMismatch,
        )?;
    }
    let identity = original_work.bind_identity().map_err(mapped)?;
    original_work.poll().map_err(mapped)?;
    Ok(CNativeDeclarationsV1 {
        resource,
        expected,
        identity,
    })
}
