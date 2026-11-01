//! Flat borrowed syntax IR avoids recursive disposal and unmetered text copies.
use crate::semantic::graph::OriginId;
/// One syntax token, never executable authority or an unchecked source fragment.
#[derive(Clone, Copy, Debug)]
pub(in crate::semantic::render::typescript) enum TypeScriptTokenV1<'a> {
    /// An ASCII identifier already selected by the target name planner.
    Identifier(&'a str),
    /// A closed TypeScript syntax keyword.
    Keyword(TypeScriptKeywordV1),
    /// A closed punctuation token.
    Punctuation(TypeScriptPunctuationV1),
    /// A scalar string literal, escaped at the TypeScript sink.
    StringLiteral(&'a str),
    /// Compiler-chosen positional parameter name, without allocated formatting.
    ParameterName(u32),
    /// An exact nonnegative literal, including fixed lengths beyond JS Number.
    Unsigned(u64),
    /// Begin a nested implementation span inside an enclosing factory.
    SpanStart { label: u32, origin: OriginId },
    /// Finish that exact nested span. Markers emit no target-language bytes.
    SpanEnd(u32),
    /// Grammar authored in the renderer. External names, values and types never
    /// enter this variant; they use the checked identifier/literal/reference IR.
    CompilerSyntax(&'static str),
}
/// Keywords used by generated declarations and module imports.
#[derive(Clone, Copy, Debug)]
pub(in crate::semantic::render::typescript) enum TypeScriptKeywordV1 {
    /// export.
    Export,
    /// declare.
    Declare,
    /// function.
    Function,
    /// class.
    Class,
    /// private.
    Private,
    /// readonly.
    Readonly,
    /// constructor.
    Constructor,
    /// type.
    Type,
    /// import.
    Import,
    /// from.
    From,
    /// never.
    Never,
    /// boolean.
    Boolean,
    /// number.
    Number,
    /// bigint.
    BigInt,
    /// const.
    Const,
    /// unique.
    Unique,
    /// symbol.
    Symbol,
    /// return.
    Return,
}
/// Punctuation admitted by the flat declaration IR.
#[derive(Clone, Copy, Debug)]
pub(in crate::semantic::render::typescript) enum TypeScriptPunctuationV1 {
    /// A space.
    Space,
    /// A line feed.
    Line,
    /// Opening parenthesis.
    OpenParen,
    /// Closing parenthesis.
    CloseParen,
    /// Opening brace.
    OpenBrace,
    /// Closing brace.
    CloseBrace,
    /// Opening type argument list.
    OpenAngle,
    /// Closing type argument list.
    CloseAngle,
    /// A comma.
    Comma,
    /// A colon.
    Colon,
    /// A semicolon.
    Semicolon,
    /// An equality token.
    Equal,
    /// A union separator.
    Union,
    /// An intersection separator.
    Intersection,
    /// A member separator.
    Dot,
    /// Opening tuple/index signature.
    OpenBracket,
    /// Closing tuple/index signature.
    CloseBracket,
}
/// A flat declaration with its genuine source or glue origin.
pub(in crate::semantic::render::typescript) struct TypeScriptDeclarationV1<'a> {
    /// Tokens owned by the emitter's typed declaration plan.
    pub tokens: &'a [TypeScriptTokenV1<'a>],
    /// Original request-local provenance.
    pub origin: OriginId,
}
/// An actual half-open UTF-8 declaration span, measured during emission.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::semantic::render::typescript) struct TypeScriptDeclarationSpanV1 {
    /// Inclusive byte start.
    pub start: u64,
    /// Exclusive byte end.
    pub end: u64,
    /// The declaration's original provenance.
    pub origin: OriginId,
}
/// Private-stage text output; this is not a published renderer or source owner.
pub(in crate::semantic::render::typescript) struct TypeScriptDeclarationTextV1 {
    /// Actual UTF-8 source bytes.
    pub bytes: Vec<u8>,
    /// Actual declaration boundaries in the same order as the input IR.
    pub spans: Vec<TypeScriptDeclarationSpanV1>,
    /// Actual nested factory/body boundaries, measured by the same output sink.
    pub marked_spans: Vec<TypeScriptMarkedSpanV1>,
}
pub(in crate::semantic::render::typescript) struct TypeScriptMarkedSpanV1 {
    pub label: u32,
    pub span: TypeScriptDeclarationSpanV1,
}
