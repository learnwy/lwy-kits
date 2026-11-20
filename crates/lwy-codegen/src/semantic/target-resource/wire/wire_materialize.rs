//! Controlled typed tape construction from the existing closed schema writer.
use super::super::TargetResourceReadErrorV1 as E;
use super::{
    codec::{
        wire_stack::Stack,
        wire_write::{Task, Writer},
    },
    wire::Wire,
};
use crate::semantic::render_control::RenderWorkV1;

/// Materialize the existing closed schema directly into its flat typed tape.
/// No serialized byte buffer or byte-parser admission is needed for a typed value.
/// The original Reader still owns reconstruction and partial iterative disposal.
pub(in crate::semantic::target_resource) fn materialize(
    value: &dyn Wire,
    limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<super::codec::wire_parse::Document, E> {
    materialize_with(limit, work, |writer| {
        writer.tasks.push(Task::Value(value));
        Ok(())
    })
}

/// Use the same closed record writer as the provisional byte path.
pub(in crate::semantic::target_resource) fn materialize_record(
    fields: &[(&'static str, &dyn Wire)],
    limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<super::codec::wire_parse::Document, E> {
    materialize_with(limit, work, |writer| writer.record(fields))
}

fn materialize_with<'a>(
    limit: u64,
    work: &mut RenderWorkV1<'_>,
    seed: impl FnOnce(&mut Writer<'a, '_, '_>) -> Result<(), E>,
) -> Result<super::codec::wire_parse::Document, E> {
    use super::codec::wire_parse::{Document, Kind, Token};
    struct Tape {
        tokens: Vec<Token>,
        open: Vec<usize>,
        bytes: u64,
        limit: u64,
    }
    impl Tape {
        fn account(&mut self, bytes: u64, work: &mut RenderWorkV1<'_>) -> Result<(), E> {
            self.bytes = self.bytes.checked_add(bytes).ok_or(E::Limit)?;
            if self.bytes > self.limit {
                work.note_resource_bound("wire_bytes", self.bytes, self.limit);
                return Err(E::Limit);
            }
            Ok(())
        }
        fn token(&mut self, kind: Kind, work: &mut RenderWorkV1<'_>) -> Result<usize, E> {
            work.unit().map_err(|_| E::Limit)?;
            if self.tokens.len() == self.tokens.capacity() {
                for _ in &self.tokens {
                    work.unit().map_err(|_| E::Limit)?;
                }
            }
            self.tokens.try_reserve(1).map_err(|_| E::Limit)?;
            let at = self.tokens.len();
            self.tokens.push(Token { kind, end: at });
            Ok(at)
        }
        fn start(&mut self, object: bool, work: &mut RenderWorkV1<'_>) -> Result<(), E> {
            let at = self.token(if object { Kind::Object } else { Kind::Array }, work)?;
            if self.open.len() == self.open.capacity() {
                for _ in &self.open {
                    work.unit().map_err(|_| E::Limit)?;
                }
            }
            self.open.try_reserve(1).map_err(|_| E::Limit)?;
            self.open.push(at);
            Ok(())
        }
        fn end(&mut self, object: bool, work: &mut RenderWorkV1<'_>) -> Result<(), E> {
            let start = self.open.pop().ok_or(E::Encoding)?;
            if !matches!(
                (&self.tokens[start].kind, object),
                (Kind::Object, true) | (Kind::Array, false)
            ) {
                return Err(E::Encoding);
            }
            let end = self.token(Kind::Null, work)?;
            self.tokens[start].end = end;
            Ok(())
        }
        fn text(&mut self, text: &str, work: &mut RenderWorkV1<'_>) -> Result<(), E> {
            // Check exact canonical JSON length before allocating/copying text.
            // UTF-8 stays UTF-8; only quote, backslash and ASCII controls escape.
            let mut length = 2u64;
            for byte in text.bytes() {
                work.unit().map_err(|_| E::Limit)?;
                length = length
                    .checked_add(match byte {
                        b'"' | b'\\' => 2,
                        0..=31 => 6,
                        _ => 1,
                    })
                    .ok_or(E::Limit)?;
            }
            self.account(length, work)?;
            work.admit_items(text.len() as u64).map_err(|_| E::Limit)?;
            let mut owned = String::new();
            owned.try_reserve_exact(text.len()).map_err(|_| E::Limit)?;
            for ch in text.chars() {
                for _ in 0..ch.len_utf8() {
                    work.unit().map_err(|_| E::Limit)?;
                }
                owned.push(ch);
            }
            self.token(Kind::Text(owned), work)?;
            Ok(())
        }
        fn field(
            &mut self,
            name: &'static str,
            bytes: u64,
            work: &mut RenderWorkV1<'_>,
        ) -> Result<(), E> {
            self.account(bytes, work)?;
            self.token(Kind::StaticField(name), work)?;
            Ok(())
        }
        fn number(
            &mut self,
            mut magnitude: u64,
            negative: bool,
            work: &mut RenderWorkV1<'_>,
        ) -> Result<(), E> {
            let mut digits = [0u8; 21];
            let mut start = digits.len();
            loop {
                work.unit().map_err(|_| E::Limit)?;
                start -= 1;
                digits[start] = b'0' + (magnitude % 10) as u8;
                magnitude /= 10;
                if magnitude == 0 {
                    break;
                }
            }
            if negative {
                start -= 1;
                digits[start] = b'-';
            }
            self.text(
                std::str::from_utf8(&digits[start..]).map_err(|_| E::Encoding)?,
                work,
            )
        }
        fn raw(&mut self, raw: &'static [u8], work: &mut RenderWorkV1<'_>) -> Result<(), E> {
            // These are the closed schema writer's structural instructions,
            // never arbitrary JSON supplied by a caller. Compound enum framing
            // has two fixed key tokens; their text accounts its own JSON bytes.
            match raw {
                b"{" => {
                    self.account(1, work)?;
                    self.start(true, work)
                }
                b"[" => {
                    self.account(1, work)?;
                    self.start(false, work)
                }
                b"}" | b"]" => {
                    self.account(1, work)?;
                    self.end(raw == b"}", work)
                }
                b"]}" => {
                    self.account(2, work)?;
                    self.end(false, work)?;
                    self.end(true, work)
                }
                b"{\"tag\":" => {
                    self.account(2, work)?;
                    self.start(true, work)?;
                    self.field("tag", const { Writer::field_bytes("tag") }, work)
                }
                b",\"fields\":[" => {
                    self.account(3, work)?;
                    self.field("fields", const { Writer::field_bytes("fields") }, work)?;
                    self.start(false, work)
                }
                b"," | b":" => self.account(1, work),
                b"null" => {
                    self.account(4, work)?;
                    self.token(Kind::Null, work)?;
                    Ok(())
                }
                b"true" | b"false" => {
                    self.account(raw.len() as u64, work)?;
                    self.token(Kind::Bool(raw == b"true"), work)?;
                    Ok(())
                }
                _ => Err(E::Encoding),
            }
        }
    }
    let mut writer = Writer {
        tasks: Stack::new(),
        pending: Stack::new(),
        work,
        output: None,
        length: 0,
        limit,
    };
    let mut tape = Tape {
        tokens: Vec::new(),
        open: Vec::new(),
        bytes: 0,
        limit,
    };
    seed(&mut writer)?;
    queue_pending(&mut writer)?;
    while let Some(task) = writer.tasks.pop() {
        writer.work.unit().map_err(|_| E::Limit)?;
        match task {
            Task::Raw(raw) => tape.raw(raw, writer.work)?,
            Task::String(text) => tape.text(text, writer.work)?,
            Task::Field { name, bytes } => tape.field(name, bytes, writer.work)?,
            Task::RecordField { name, bytes, comma } => {
                if comma {
                    tape.raw(b",", writer.work)?;
                }
                tape.field(name, bytes, writer.work)?;
                tape.raw(b":", writer.work)?;
            }
            Task::Unsigned(value) => tape.number(value, false, writer.work)?,
            Task::Editor(value) => {
                tape.number(u64::from(value.unsigned_abs()), value < 0, writer.work)?
            }
            Task::Value(value) => {
                value.write(&mut writer)?;
                queue_pending(&mut writer)?;
            }
        }
    }
    if !tape.open.is_empty()
        || tape
            .tokens
            .first()
            .is_none_or(|root| root.end != tape.tokens.len() - 1)
    {
        return Err(E::Encoding);
    }
    Ok(Document {
        tokens: tape.tokens,
    })
}

fn queue_pending(writer: &mut Writer<'_, '_, '_>) -> Result<(), E> {
    while let Some(task) = writer.pending.pop() {
        writer.work.unit().map_err(|_| E::Limit)?;
        writer.tasks.push(task);
    }
    Ok(())
}
