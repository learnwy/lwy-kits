//! Deterministic C spelling, with no source spelling interpolated as C syntax.
use super::{context::*, output::Ledger};
use crate::semantic::{graph::*, request::*, validate::*};
use sha2::{Digest as _, Sha256};
use std::fmt::{self, Write};
pub(super) fn digest(bytes: &[u8]) -> Digest {
    Digest(format!("{:x}", Sha256::digest(bytes)))
}
struct HashWriter<'a, 'b> {
    hash: Sha256,
    ledger: &'a mut Ledger<'b>,
}
impl Write for HashWriter<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.ledger.charge(s.len()).map_err(|_| fmt::Error)?;
        self.hash.update(s.as_bytes());
        Ok(())
    }
}
pub(super) fn namespace(
    r: &TypeEmissionRequest,
    options: &CRenderOptions<'_>,
    ledger: &mut Ledger<'_>,
) -> Result<String, RenderRejected> {
    let mut writer = HashWriter {
        hash: Sha256::new(),
        ledger,
    };
    // This emitter-versioned local identity includes full package contents and
    // specialization tuples; it is never an owner-assigned wire identity.
    writer
        .write_fmt(format_args!(
            "lwy.c.types.v2:{r:?}:{:?}:{:?}:{:?}",
            options.abi, options.helpers, options.factories
        ))
        .map_err(|_| failure(RenderRejectCode::Limit, ValidationIssue::Steps))?;
    Ok(format!("lwyg_{:x}", writer.hash.finalize()))
}
pub(super) fn token(namespace: &str, meaning: &str) -> String {
    let hash = digest(format!("{namespace}:{meaning}").as_bytes());
    format!("lwyg_{}", &hash.0[..24])
}
pub(super) fn c_string(s: &str, ledger: &mut Ledger<'_>) -> Result<String, RenderRejected> {
    ledger.charge(s.len())?;
    // Fixed-width octal prevents adjacent hex digits extending an escape and
    // protects quotes, controls, UTF-8 bytes and C17 trigraphs alike.
    let size = s
        .len()
        .checked_mul(4)
        .and_then(|n| n.checked_add(2))
        .ok_or_else(|| failure(RenderRejectCode::Limit, ValidationIssue::Limits))?;
    if size as u64 > ledger.bytes {
        return Err(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
    }
    ledger.charge(size)?;
    let mut out = String::with_capacity(size);
    out.push('"');
    for byte in s.bytes() {
        out.push('\\');
        out.push(char::from(b'0' + (byte >> 6)));
        out.push(char::from(b'0' + ((byte >> 3) & 7)));
        out.push(char::from(b'0' + (byte & 7)));
    }
    out.push('"');
    Ok(out)
}
pub(super) fn text(s: &str, ledger: &mut Ledger<'_>) -> Result<String, RenderRejected> {
    Ok(format!(
        "{{(const uint8_t *){}, {}u}}",
        c_string(s, ledger)?,
        s.len()
    ))
}
pub(super) fn native_ident(s: &str) -> bool {
    // The unconditional prelude imports limits.h and Value's
    // stdbool.h/stddef.h/stdint.h closure. These exact C17 macro spellings
    // expand in an export declaration; ordinary uppercase names remain legal.
    crate::semantic::validate::valid_ident(s)
        && !s.starts_with('_')
        && !s.starts_with("LWY_")
        && !s.ends_with("_t")
        && ![
            "INT",
            "UINT",
            "SIZE",
            "PTRDIFF",
            "WCHAR",
            "WINT",
            "SIG_ATOMIC",
        ]
        .iter()
        .any(|p| {
            s.starts_with(p) && (s.ends_with("_MAX") || s.ends_with("_MIN") || s.ends_with("_C"))
        })
        && !matches!(
            s,
            "bool"
                | "true"
                | "false"
                | "NULL"
                | "CHAR_BIT"
                | "SCHAR_MIN"
                | "SCHAR_MAX"
                | "UCHAR_MAX"
                | "CHAR_MIN"
                | "CHAR_MAX"
                | "MB_LEN_MAX"
                | "SHRT_MIN"
                | "SHRT_MAX"
                | "USHRT_MAX"
                | "LONG_MIN"
                | "LONG_MAX"
                | "ULONG_MAX"
                | "LLONG_MIN"
                | "LLONG_MAX"
                | "ULLONG_MAX"
                | "offsetof"
                | "auto"
                | "break"
                | "case"
                | "char"
                | "const"
                | "continue"
                | "default"
                | "do"
                | "double"
                | "else"
                | "enum"
                | "extern"
                | "float"
                | "for"
                | "goto"
                | "if"
                | "inline"
                | "int"
                | "long"
                | "register"
                | "restrict"
                | "return"
                | "short"
                | "signed"
                | "sizeof"
                | "static"
                | "struct"
                | "switch"
                | "typedef"
                | "union"
                | "unsigned"
                | "void"
                | "volatile"
                | "while"
        )
}
