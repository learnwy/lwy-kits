//! Flat canonical JSON tape; nesting never consumes the host call stack.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::wire_stack::Stack;
use crate::semantic::render_control::RenderWorkV1;
pub(in crate::semantic::target_resource) enum Kind {
    Object,
    Array,
    Text(String),
    // Only compile-time schema keys in typed materialization; never a payload alias.
    StaticField(&'static str),
    Bool(bool),
    Null,
}
pub(in crate::semantic::target_resource) struct Token {
    pub(in crate::semantic::target_resource) kind: Kind,
    pub(in crate::semantic::target_resource) end: usize,
}
pub(in crate::semantic) struct Document {
    pub(in crate::semantic::target_resource) tokens: Vec<Token>,
}
#[derive(Clone, Copy)]
enum Phase {
    Value,
    ValueOrEnd,
    Key,
    KeyOrEnd,
    Colon,
    After,
}
struct Frame {
    start: usize,
    object: bool,
    root: bool,
    phase: Phase,
}
fn byte(input: &[u8], at: &mut usize, work: &mut RenderWorkV1<'_>) -> Result<u8, E> {
    work.unit().map_err(|_| E::Limit)?;
    let value = *input.get(*at).ok_or(E::Encoding)?;
    *at += 1;
    Ok(value)
}
fn text(input: &[u8], at: &mut usize, work: &mut RenderWorkV1<'_>) -> Result<String, E> {
    if byte(input, at, work)? != b'"' {
        return Err(E::Encoding);
    }
    let start = *at;
    let mut scan = start;
    let mut escaped = false;
    loop {
        let value = byte(input, &mut scan, work)?;
        if value == b'"' && !escaped {
            break;
        }
        escaped = value == b'\\' && !escaped;
    }
    work.admit_items((scan - start) as u64)
        .map_err(|_| E::Limit)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(scan - start)
        .map_err(|_| E::Limit)?;
    while *at < scan - 1 {
        let value = byte(input, at, work)?;
        if value == b'\\' {
            let escape = byte(input, at, work)?;
            let decoded = match escape {
                b'"' | b'\\' => escape,
                b'u' => {
                    if byte(input, at, work)? != b'0' || byte(input, at, work)? != b'0' {
                        return Err(E::Encoding);
                    }
                    let hex = |b| match b {
                        b'0'..=b'9' => Ok(b - b'0'),
                        b'a'..=b'f' => Ok(b - b'a' + 10),
                        _ => Err(E::Encoding),
                    };
                    let high = hex(byte(input, at, work)?)?;
                    let low = hex(byte(input, at, work)?)?;
                    let decoded = high * 16 + low;
                    if decoded > 31 {
                        return Err(E::Encoding);
                    }
                    decoded
                }
                _ => return Err(E::Encoding),
            };
            work.unit().map_err(|_| E::Limit)?;
            output.push(decoded);
        } else if value < 32 || value == b'"' {
            return Err(E::Encoding);
        } else if value < 128 {
            work.unit().map_err(|_| E::Limit)?;
            output.push(value);
        } else {
            let width = match value {
                0xc2..=0xdf => 2,
                0xe0..=0xef => 3,
                0xf0..=0xf4 => 4,
                _ => return Err(E::Encoding),
            };
            let mut scalar = [0; 4];
            scalar[0] = value;
            for slot in scalar.iter_mut().take(width).skip(1) {
                *slot = byte(input, at, work)?;
            }
            work.unit().map_err(|_| E::Limit)?;
            let scalar = std::str::from_utf8(&scalar[..width]).map_err(|_| E::Encoding)?;
            for byte in scalar.bytes() {
                work.unit().map_err(|_| E::Limit)?;
                output.push(byte);
            }
        }
    }
    if *at != scan - 1 || byte(input, at, work)? != b'"' {
        return Err(E::Encoding);
    }
    // SAFETY: ASCII and decoded escapes above are single ASCII bytes. Every
    // non-ASCII run is validated as one complete UTF-8 scalar before its bytes
    // are appended. No other bytes enter output. Moving the allocation avoids
    // a second, uninterruptible validation of the complete variable-size string.
    Ok(unsafe { String::from_utf8_unchecked(output) })
}
fn literal(
    input: &[u8],
    at: &mut usize,
    expected: &[u8],
    work: &mut RenderWorkV1<'_>,
) -> Result<(), E> {
    for expected in expected {
        if byte(input, at, work)? != *expected {
            return Err(E::Encoding);
        }
    }
    Ok(())
}
pub(in crate::semantic) fn parse(input: &[u8], work: &mut RenderWorkV1<'_>) -> Result<Document, E> {
    work.admit_items(input.len() as u64).map_err(|_| E::Limit)?;
    let mut tokens: Vec<Token> = Vec::new();
    tokens
        .try_reserve_exact(input.len())
        .map_err(|_| E::Limit)?;
    let mut frames = Stack::new();
    frames.push(Frame {
        start: 0,
        object: false,
        root: true,
        phase: Phase::Value,
    });
    let mut at = 0;
    while let Some(frame) = frames.top_mut() {
        work.unit().map_err(|_| E::Limit)?;
        match frame.phase {
            Phase::After if frame.root => {
                if at != input.len() {
                    return Err(E::Encoding);
                }
                frames.pop();
            }
            Phase::Colon => {
                if byte(input, &mut at, work)? != b':' {
                    return Err(E::Encoding);
                }
                frame.phase = Phase::Value;
            }
            Phase::After => {
                let delimiter = byte(input, &mut at, work)?;
                if delimiter == b',' {
                    frame.phase = if frame.object {
                        Phase::Key
                    } else {
                        Phase::Value
                    };
                } else if delimiter == if frame.object { b'}' } else { b']' } {
                    let frame = frames.pop().ok_or(E::Encoding)?;
                    tokens[frame.start].end = tokens.len();
                    tokens.push(Token {
                        kind: Kind::Null,
                        end: tokens.len(),
                    });
                } else {
                    return Err(E::Encoding);
                }
            }
            Phase::Key | Phase::KeyOrEnd => {
                if matches!(frame.phase, Phase::KeyOrEnd) && input.get(at) == Some(&b'}') {
                    byte(input, &mut at, work)?;
                    let frame = frames.pop().ok_or(E::Encoding)?;
                    tokens[frame.start].end = tokens.len();
                    tokens.push(Token {
                        kind: Kind::Null,
                        end: tokens.len(),
                    });
                } else {
                    let value = text(input, &mut at, work)?;
                    tokens.push(Token {
                        kind: Kind::Text(value),
                        end: tokens.len(),
                    });
                    frame.phase = Phase::Colon;
                }
            }
            Phase::Value | Phase::ValueOrEnd => {
                if matches!(frame.phase, Phase::ValueOrEnd) && input.get(at) == Some(&b']') {
                    byte(input, &mut at, work)?;
                    let frame = frames.pop().ok_or(E::Encoding)?;
                    tokens[frame.start].end = tokens.len();
                    tokens.push(Token {
                        kind: Kind::Null,
                        end: tokens.len(),
                    });
                    continue;
                }
                frame.phase = Phase::After;
                let kind = match input.get(at).copied().ok_or(E::Encoding)? {
                    b'{' | b'[' => {
                        let object = byte(input, &mut at, work)? == b'{';
                        frames.push(Frame {
                            start: tokens.len(),
                            object,
                            root: false,
                            phase: if object {
                                Phase::KeyOrEnd
                            } else {
                                Phase::ValueOrEnd
                            },
                        });
                        if object { Kind::Object } else { Kind::Array }
                    }
                    b'"' => Kind::Text(text(input, &mut at, work)?),
                    b't' => {
                        literal(input, &mut at, b"true", work)?;
                        Kind::Bool(true)
                    }
                    b'f' => {
                        literal(input, &mut at, b"false", work)?;
                        Kind::Bool(false)
                    }
                    b'n' => {
                        literal(input, &mut at, b"null", work)?;
                        Kind::Null
                    }
                    _ => return Err(E::Encoding),
                };
                tokens.push(Token {
                    kind,
                    end: tokens.len(),
                });
            }
        }
    }
    if tokens.is_empty() {
        return Err(E::Encoding);
    }
    Ok(Document { tokens })
}
