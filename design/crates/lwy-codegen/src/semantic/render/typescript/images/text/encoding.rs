//! Flat borrowed syntax IR avoids recursive disposal and unmetered text copies.
use super::model::*;
use crate::semantic::{
    render_control::SourceTypeRenderErrorV1,
    validate::{RenderDiagnostic, RenderRejectCode, RenderRejected, Severity, ValidationIssue},
};
pub(in crate::semantic::render::typescript) fn keyword(value: TypeScriptKeywordV1) -> &'static str {
    use TypeScriptKeywordV1::*;
    match value {
        #[cfg(test)]
        Export => "export",
        #[cfg(test)]
        Declare => "declare",
        Function => "function",
        #[cfg(test)]
        Class => "class",
        #[cfg(test)]
        Private => "private",
        Readonly => "readonly",
        #[cfg(test)]
        Constructor => "constructor",
        #[cfg(test)]
        Type => "type",
        #[cfg(test)]
        Never => "never",
        #[cfg(test)]
        Boolean => "boolean",
        #[cfg(test)]
        BigInt => "bigint",
        Return => "return",
    }
}
pub(in crate::semantic::render::typescript) fn punctuation(
    value: TypeScriptPunctuationV1,
) -> &'static str {
    use TypeScriptPunctuationV1::*;
    match value {
        Space => " ",
        Line => "\n",
        OpenParen => "(",
        CloseParen => ")",
        OpenBrace => "{",
        CloseBrace => "}",
        OpenAngle => "<",
        CloseAngle => ">",
        Comma => ",",
        Colon => ":",
        Semicolon => ";",
        #[cfg(test)]
        Equal => "=",
        Union => "|",
        #[cfg(test)]
        OpenBracket => "[",
        #[cfg(test)]
        CloseBracket => "]",
    }
}
pub(in crate::semantic::render::typescript) fn error(
    code: RenderRejectCode,
    issue: ValidationIssue,
) -> RenderRejected {
    RenderRejected {
        code,
        issue,
        diagnostics: vec![RenderDiagnostic {
            code: "render.typescript.text".into(),
            severity: Severity::Error,
            message: "TypeScript declaration text rejected".into(),
            origin: None,
            related: vec![],
        }],
    }
}
pub(in crate::semantic::render::typescript) fn identifier<
    'r,
    W: crate::semantic::render::typescript::work::EmissionWork<'r>,
>(
    value: &str,
    owner: &mut W,
) -> Result<(), SourceTypeRenderErrorV1> {
    if value.is_empty() {
        return owner.reject(error(
            RenderRejectCode::NameCollision,
            ValidationIssue::Name,
        ));
    }
    for (index, byte) in value.bytes().enumerate() {
        owner.unit()?;
        if !(byte.is_ascii_alphabetic()
            || byte == b'_'
            || byte == b'$'
            || (index != 0 && byte.is_ascii_digit()))
        {
            return owner.reject(error(
                RenderRejectCode::NameCollision,
                ValidationIssue::Name,
            ));
        }
    }
    // The name planner must escape reserved tokens rather than insert syntax.
    for word in [
        "await",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "debugger",
        "default",
        "delete",
        "do",
        "else",
        "enum",
        "export",
        "extends",
        "false",
        "finally",
        "for",
        "function",
        "if",
        "implements",
        "import",
        "in",
        "instanceof",
        "interface",
        "let",
        "new",
        "null",
        "package",
        "private",
        "protected",
        "public",
        "return",
        "static",
        "super",
        "switch",
        "this",
        "throw",
        "true",
        "try",
        "typeof",
        "var",
        "void",
        "while",
        "with",
        "yield",
    ] {
        if owner
            .compare_bytes(value.as_bytes(), word.as_bytes())?
            .is_eq()
        {
            return owner.reject(error(
                RenderRejectCode::NameCollision,
                ValidationIssue::Name,
            ));
        }
    }
    Ok(())
}
pub(in crate::semantic::render::typescript) fn token_bytes<
    'r,
    W: crate::semantic::render::typescript::work::EmissionWork<'r>,
>(
    token: TypeScriptTokenV1<'_>,
    owner: &mut W,
    sink: &mut impl FnMut(&[u8], &mut W) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<(), SourceTypeRenderErrorV1> {
    owner.unit()?;
    match token {
        TypeScriptTokenV1::SpanStart { .. } | TypeScriptTokenV1::SpanEnd(_) => Ok(()),
        TypeScriptTokenV1::CompilerSyntax(syntax) => sink(syntax.as_bytes(), owner),
        TypeScriptTokenV1::CodecCall {
            namespace, export, ..
        } => {
            identifier(namespace, owner)?;
            sink(namespace.as_bytes(), owner)?;
            sink(b".", owner)?;
            sink(export.export_name().as_bytes(), owner)?;
            sink(b"(", owner)
        }
        TypeScriptTokenV1::CodecImport { namespace } => {
            identifier(namespace, owner)?;
            sink(b"import * as ", owner)?;
            sink(namespace.as_bytes(), owner)?;
            sink(b" from \"@learnwy/app-core/runtime\";\n", owner)
        }
        TypeScriptTokenV1::ParameterName(index) => {
            sink(b"p", owner)?;
            let mut digits = [0u8; 10];
            let mut at = digits.len();
            let mut remaining = index;
            loop {
                owner.unit()?;
                at -= 1;
                digits[at] = b'0' + (remaining % 10) as u8;
                remaining /= 10;
                if remaining == 0 {
                    break;
                }
            }
            sink(&digits[at..], owner)
        }
        TypeScriptTokenV1::Unsigned(value) => {
            let mut digits = [0u8; 20];
            let mut at = digits.len();
            let mut remaining = value;
            loop {
                owner.unit()?;
                at -= 1;
                digits[at] = b'0' + (remaining % 10) as u8;
                remaining /= 10;
                if remaining == 0 {
                    break;
                }
            }
            sink(&digits[at..], owner)
        }
        TypeScriptTokenV1::Identifier(value) => {
            identifier(value, owner)?;
            sink(value.as_bytes(), owner)
        }
        TypeScriptTokenV1::Keyword(value) => sink(keyword(value).as_bytes(), owner),
        TypeScriptTokenV1::Punctuation(value) => sink(punctuation(value).as_bytes(), owner),
        TypeScriptTokenV1::StringLiteral(value) => {
            sink(b"\"", owner)?;
            const HEX: &[u8; 16] = b"0123456789abcdef";
            for scalar in value.chars() {
                owner.unit()?;
                match scalar {
                    '"' => sink(b"\\\"", owner)?,
                    '\\' => sink(b"\\\\", owner)?,
                    '\u{2028}' => sink(b"\\u2028", owner)?,
                    '\u{2029}' => sink(b"\\u2029", owner)?,
                    c if c <= '\u{1f}' => {
                        let b = c as u8;
                        sink(
                            &[
                                b'\\',
                                b'u',
                                b'0',
                                b'0',
                                HEX[usize::from(b >> 4)],
                                HEX[usize::from(b & 15)],
                            ],
                            owner,
                        )?;
                    }
                    c => {
                        let mut bytes = [0; 4];
                        sink(c.encode_utf8(&mut bytes).as_bytes(), owner)?;
                    }
                }
            }
            sink(b"\"", owner)
        }
    }
}
