//! Validate plain identity and confined path values, without reading sources.
use super::{RenderRejected, ValidationIssue, invalid};
use crate::semantic::{graph::*, request::*};
pub(crate) fn ident(s: &str) -> bool {
    let mut chars = s.chars();
    s != "_"
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
pub(crate) fn ascii_id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-/:@".contains(&c))
}
pub(crate) fn digest(d: &Digest) -> bool {
    d.0.len() == 64
        && d.0
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
pub(crate) fn revision(r: &Revision) -> bool {
    ascii_id(&r.component) && r.major > 0 && digest(&r.content)
}
fn semver_part(part: &Option<String>, prerelease: bool) -> bool {
    part.as_ref().is_none_or(|s| {
        s.split('.').all(|p| {
            !p.is_empty()
                && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
                && !(prerelease
                    && p.len() > 1
                    && p.bytes().all(|c| c.is_ascii_digit())
                    && p.starts_with('0'))
        })
    })
}
pub(crate) fn package(p: &PackageInstanceId) -> bool {
    ascii_id(&p.name)
        && digest(&p.source)
        && semver_part(&p.version.prerelease, true)
        && semver_part(&p.version.build, false)
}
pub(crate) fn module(m: &ModuleId) -> bool {
    package(&m.package) && !m.path.is_empty() && m.path.iter().all(|s| ident(s))
}
pub(crate) fn symbol(s: &RenderSymbolId) -> bool {
    use DeclarationKind::*;
    module(&s.module)
        && !s.declaration_path.is_empty()
        && s.declaration_path.iter().all(|s| ident(s))
        && if matches!(s.kind, Local | Parameter | Method) {
            s.occurrence.is_some()
        } else {
            s.occurrence.is_none()
        }
}
pub(crate) fn operation(o: &OperationRef) -> bool {
    ascii_id(&o.interface_id) && o.version > 0 && ident(&o.operation)
}
/// Confined cross-platform artifact path, rejecting traversal and reserved file names.
pub(crate) fn path(s: &str) -> bool {
    !s.is_empty()
        && !s.contains(['\\', ':', '\0'])
        && s.split('/').all(|part| {
            let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with(['.', ' '])
                && !part
                    .chars()
                    .any(|c| c.is_control() || "<>\"|?*".contains(c))
                && !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                && !(stem.len() == 4
                    && (stem.starts_with("COM") || stem.starts_with("LPT"))
                    && matches!(stem.as_bytes()[3], b'1'..=b'9'))
        })
}
pub(crate) fn require(condition: bool, issue: ValidationIssue) -> Result<(), RenderRejected> {
    if condition {
        Ok(())
    } else {
        Err(invalid(issue))
    }
}
pub(crate) fn abi(a: &RenderAbiContract, exported: bool) -> bool {
    ascii_id(&a.id)
        && a.major > 0
        && ascii_id(&a.target_triple)
        && matches!(a.pointer_bits, 16 | 32 | 64)
        && a.byte_bits == 8
        && (!exported || a.layout == AbiLayout::OpaqueV1)
        && a.allocator_id.as_ref().is_none_or(|s| ascii_id(s))
        && revision(&a.thread_contract)
}
