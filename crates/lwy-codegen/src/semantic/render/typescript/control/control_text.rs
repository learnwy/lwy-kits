//! Concrete callback sums and opaque runtime control declarations.
use super::control_ir::*;
use super::role_text::{TypeName, name};
use super::super::text::*;
use super::super::tokens::Tokens;
use crate::semantic::render_control::SourceTypeRenderErrorV1;
use TypeScriptKeywordV1 as K;
use TypeScriptPunctuationV1 as P;
use TypeScriptTokenV1 as T;
pub(in crate::semantic::render::typescript) struct ControlTextNames<'a> {
    pub frame: &'a str,
    pub call: &'a str,
}
fn property<'r, 'a>(
    tokens: &mut Tokens<'a>,
    key: &'a str,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.extend(
        [
            T::Keyword(K::Readonly),
            T::Punctuation(P::Space),
            T::Identifier(key),
            T::Punctuation(P::Colon),
        ],
        owner,
    )
}
fn channel<'r, 'a>(
    tokens: &mut Tokens<'a>,
    index: u32,
    kind: &'a str,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.push(T::Punctuation(P::OpenBrace), owner)?;
    property(tokens, "kind", owner)?;
    tokens.extend(
        [T::StringLiteral(kind), T::Punctuation(P::Semicolon)],
        owner,
    )?;
    property(tokens, "channel", owner)?;
    tokens.extend(
        [T::Unsigned(u64::from(index)), T::Punctuation(P::Semicolon)],
        owner,
    )
}
fn callback<'r, 'a>(
    tokens: &mut Tokens<'a>,
    case: &CallbackCase<'a>,
    request: bool,
    types: &'a [TypeName<'a>],
    ports: &ControlTextNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<(), SourceTypeRenderErrorV1> {
    channel(
        tokens,
        case.index,
        if request { "invoke" } else { "return" },
        owner,
    )?;
    if request {
        property(tokens, "callable", owner)?;
        tokens.extend(
            [
                T::Identifier(name(case.callable, types, owner)?),
                T::Punctuation(P::Semicolon),
            ],
            owner,
        )?;
        property(tokens, "arguments", owner)?;
        tokens.extend(
            [
                T::Keyword(K::Readonly),
                T::Punctuation(P::Space),
                T::Punctuation(P::OpenBracket),
            ],
            owner,
        )?;
        for (index, parameter) in case.parameters.iter().enumerate() {
            owner.unit()?;
            if index != 0 {
                tokens.push(T::Punctuation(P::Comma), owner)?;
            }
            tokens.push(T::Identifier(name(&parameter.r#type, types, owner)?), owner)?;
        }
        tokens.extend(
            [
                T::Punctuation(P::CloseBracket),
                T::Punctuation(P::Semicolon),
            ],
            owner,
        )?;
    } else {
        property(tokens, "value", owner)?;
        tokens.extend(
            [
                T::Identifier(ports.call),
                T::Punctuation(P::OpenAngle),
                T::Identifier(name(case.result, types, owner)?),
                T::Punctuation(P::CloseAngle),
                T::Punctuation(P::Semicolon),
            ],
            owner,
        )?;
    }
    tokens.push(T::Punctuation(P::CloseBrace), owner)
}
pub(in crate::semantic::render::typescript) fn declaration_tokens<'r, 'a>(
    declaration: &ControlDeclaration<'a>,
    types: &'a [TypeName<'a>],
    ports: &ControlTextNames<'a>,
    owner: &mut impl crate::semantic::render::typescript::work::EmissionWork<'r>,
) -> Result<Vec<T<'a>>, SourceTypeRenderErrorV1> {
    let mut tokens = Tokens::new();
    tokens.extend([T::Keyword(K::Export), T::Punctuation(P::Space)], owner)?;
    let callbacks = match &declaration.body {
        ControlBody::CallbackRequest(cases) => Some((cases, true)),
        ControlBody::CallbackReturn(cases) => Some((cases, false)),
        _ => None,
    };
    if let Some((cases, request)) = callbacks {
        tokens.extend(
            [
                T::Keyword(K::Type),
                T::Punctuation(P::Space),
                T::Identifier(&declaration.target.name),
                T::Punctuation(P::Equal),
            ],
            owner,
        )?;
        if cases.is_empty() {
            tokens.push(T::Keyword(K::Never), owner)?;
        }
        for (index, case) in cases.iter().enumerate() {
            owner.unit()?;
            if index != 0 {
                tokens.push(T::Punctuation(P::Union), owner)?;
            }
            callback(&mut tokens, case, request, types, ports, owner)?;
        }
        tokens.extend(
            [T::Punctuation(P::Semicolon), T::Punctuation(P::Line)],
            owner,
        )?;
        return Ok(tokens.finish());
    }
    tokens.extend(
        [
            T::Keyword(K::Declare),
            T::Punctuation(P::Space),
            T::Keyword(K::Class),
            T::Punctuation(P::Space),
            T::Identifier(&declaration.target.name),
            T::Punctuation(P::OpenBrace),
            T::Keyword(K::Private),
            T::Punctuation(P::Space),
            T::Keyword(K::Constructor),
            T::Punctuation(P::OpenParen),
            T::Punctuation(P::CloseParen),
            T::Punctuation(P::Semicolon),
            T::Keyword(K::Private),
            T::Punctuation(P::Space),
            T::Keyword(K::Readonly),
            T::Punctuation(P::Space),
            T::Identifier("state"),
            T::Punctuation(P::Colon),
        ],
        owner,
    )?;
    match &declaration.body {
        ControlBody::HelperFrame => tokens.push(T::Identifier(ports.frame), owner)?,
        ControlBody::CancellationAck => {
            tokens.push(T::StringLiteral(&declaration.target.name), owner)?
        }
        ControlBody::Activation { result, .. } => {
            tokens.push(T::Punctuation(P::OpenBrace), owner)?;
            property(&mut tokens, "frame", owner)?;
            tokens.extend(
                [T::Identifier(ports.frame), T::Punctuation(P::Semicolon)],
                owner,
            )?;
            property(&mut tokens, "result", owner)?;
            tokens.extend(
                [
                    T::Identifier(name(result, types, owner)?),
                    T::Punctuation(P::CloseBrace),
                ],
                owner,
            )?;
        }
        ControlBody::CompletionSlot { result, .. } => tokens.extend(
            [
                T::Identifier(ports.call),
                T::Punctuation(P::OpenAngle),
                T::Identifier(name(result, types, owner)?),
                T::Punctuation(P::CloseAngle),
            ],
            owner,
        )?,
        ControlBody::ResumeEvent(events) => {
            if events.is_empty() {
                tokens.push(T::Keyword(K::Never), owner)?;
            }
            for (index, event) in events.iter().enumerate() {
                owner.unit()?;
                if index != 0 {
                    tokens.push(T::Punctuation(P::Union), owner)?;
                }
                match event {
                    EventCase::Callback(case) => {
                        callback(&mut tokens, case, false, types, ports, owner)?
                    }
                    EventCase::Native {
                        index,
                        contract,
                        protocol,
                        completion,
                        disposal,
                        ..
                    } => {
                        channel(&mut tokens, *index, "native", owner)?;
                        for (property_name, value) in [
                            ("contract", contract.component.as_str()),
                            ("revision", contract.content.0.as_str()),
                            ("protocol", *protocol),
                            ("completion", *completion),
                            ("disposal", *disposal),
                        ] {
                            property(&mut tokens, property_name, owner)?;
                            tokens.extend(
                                [T::StringLiteral(value), T::Punctuation(P::Semicolon)],
                                owner,
                            )?;
                        }
                        tokens.push(T::Punctuation(P::CloseBrace), owner)?;
                    }
                }
            }
        }
        ControlBody::CallbackRequest(_) | ControlBody::CallbackReturn(_) => {
            unreachable!("aliases emitted above")
        }
    }
    tokens.extend(
        [
            T::Punctuation(P::Semicolon),
            T::Punctuation(P::CloseBrace),
            T::Punctuation(P::Line),
        ],
        owner,
    )?;
    owner.poll()?;
    Ok(tokens.finish())
}
