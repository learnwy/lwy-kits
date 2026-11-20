//! Iterative closed wire writer, shared by resources and canonical key encoding.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::super::wire::Wire;
use super::wire_stack::Stack;
use crate::semantic::render_control::{RenderBufferV1, RenderWorkV1};
pub(in crate::semantic::target_resource) enum Task<'a> {
    Raw(&'static [u8]),
    String(&'a str),
    Field {
        name: &'static str,
        bytes: u64,
    },
    RecordField {
        name: &'static str,
        bytes: u64,
        comma: bool,
    },
    Value(&'a dyn Wire),
    Unsigned(u64),
    Editor(i32),
}
pub(in crate::semantic) struct Writer<'a, 'w, 'p> {
    pub(in crate::semantic::target_resource) tasks: Stack<Task<'a>>,
    pub(in crate::semantic::target_resource) pending: Stack<Task<'a>>,
    pub(in crate::semantic::target_resource) work: &'w mut RenderWorkV1<'p>,
    pub(in crate::semantic::target_resource) output: Option<RenderBufferV1>,
    pub(in crate::semantic::target_resource) length: u64,
    pub(in crate::semantic::target_resource) limit: u64,
}
impl<'a, 'w, 'p> Writer<'a, 'w, 'p> {
    pub(in crate::semantic::target_resource) fn unit(&mut self) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)
    }
    fn bytes(&mut self, bytes: &[u8]) -> Result<(), E> {
        let Some(length) = self.length.checked_add(bytes.len() as u64) else {
            return Err(E::Limit);
        };
        if length > self.limit {
            self.work
                .note_resource_bound("wire_bytes", length, self.limit);
            return Err(E::Limit);
        }
        if let Some(output) = &mut self.output {
            output
                .append(bytes, self.limit, self.work)
                .map_err(|_| E::Limit)?;
        } else {
            for _ in bytes {
                self.work.unit().map_err(|_| E::Limit)?;
            }
        }
        self.length = length;
        Ok(())
    }
    pub(in crate::semantic::target_resource) fn raw(
        &mut self,
        value: &'static [u8],
    ) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Raw(value));
        Ok(())
    }
    pub(in crate::semantic::target_resource) fn text(&mut self, value: &'a str) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::String(value));
        Ok(())
    }
    pub(in crate::semantic::target_resource) fn value(
        &mut self,
        value: &'a dyn Wire,
    ) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Value(value));
        Ok(())
    }
    pub(in crate::semantic::target_resource) fn unsigned(&mut self, value: u64) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Unsigned(value));
        Ok(())
    }
    pub(in crate::semantic::target_resource) fn editor(&mut self, value: i32) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Editor(value));
        Ok(())
    }
    /// Canonical JSON size of one immutable schema key, evaluated by the
    /// schema macro at compile time. Payload strings never use this path.
    pub(in crate::semantic) const fn field_bytes(name: &str) -> u64 {
        let bytes = name.as_bytes();
        let mut at = if bytes.len() >= 2 && bytes[0] == b'r' && bytes[1] == b'#' {
            2
        } else {
            0
        };
        let mut length = 2;
        while at < bytes.len() {
            length += match bytes[at] {
                b'"' | b'\\' => 2,
                0..=31 => 6,
                _ => 1,
            };
            at += 1;
        }
        length
    }
    pub(in crate::semantic) fn record_static(
        &mut self,
        fields: &[(&'static str, u64, &'a dyn Wire)],
    ) -> Result<(), E> {
        self.raw(b"{")?;
        for (index, (name, bytes, value)) in fields.iter().enumerate() {
            if index != 0 {
                self.raw(b",")?;
            }
            self.work.unit().map_err(|_| E::Limit)?;
            self.pending.push(Task::Field {
                name: name.strip_prefix("r#").unwrap_or(name),
                bytes: *bytes,
            });
            self.raw(b":")?;
            self.value(*value)?;
        }
        self.raw(b"}")
    }
    pub(in crate::semantic) fn record(
        &mut self,
        fields: &[(&'static str, &'a dyn Wire)],
    ) -> Result<(), E> {
        self.raw(b"{")?;
        for (index, (name, value)) in fields.iter().enumerate() {
            if index != 0 {
                self.raw(b",")?;
            }
            self.text(name.strip_prefix("r#").unwrap_or(name))?;
            self.raw(b":")?;
            self.value(*value)?;
        }
        self.raw(b"}")
    }
    pub(in crate::semantic) fn variant(
        &mut self,
        tag: &'static str,
        values: &[&'a dyn Wire],
    ) -> Result<(), E> {
        self.raw(b"{\"tag\":")?;
        self.text(tag)?;
        self.raw(b",\"fields\":[")?;
        for (index, value) in values.iter().enumerate() {
            if index != 0 {
                self.raw(b",")?;
            }
            self.value(*value)?;
        }
        self.raw(b"]}")
    }
    fn string(&mut self, value: &str) -> Result<(), E> {
        self.bytes(b"\"")?;
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for byte in value.bytes() {
            match byte {
                b'"' => self.bytes(b"\\\"")?,
                b'\\' => self.bytes(b"\\\\")?,
                0..=31 => self.bytes(&[
                    b'\\',
                    b'u',
                    b'0',
                    b'0',
                    HEX[usize::from(byte >> 4)],
                    HEX[usize::from(byte & 15)],
                ])?,
                _ => self.bytes(&[byte])?,
            }
        }
        self.bytes(b"\"")
    }
    fn decimal(&mut self, mut magnitude: u64, negative: bool) -> Result<(), E> {
        let mut digits = [0u8; 20];
        let mut start = digits.len();
        loop {
            self.unit()?;
            start -= 1;
            digits[start] = b'0' + (magnitude % 10) as u8;
            magnitude /= 10;
            if magnitude == 0 {
                break;
            }
        }
        self.bytes(b"\"")?;
        if negative {
            self.bytes(b"-")?;
        }
        self.bytes(&digits[start..])?;
        self.bytes(b"\"")
    }
    fn run(&mut self, value: &'a dyn Wire) -> Result<(), E> {
        self.run_visit(value, &mut |_, _| Ok(()))
    }
    #[cfg(test)]
    pub(in crate::semantic::target_resource) fn run_for_test(
        &mut self,
        value: &'a dyn Wire,
    ) -> Result<(), E> {
        self.run(value)
    }
    fn run_visit(
        &mut self,
        value: &'a dyn Wire,
        visitor: &mut dyn FnMut(&dyn Wire, &mut RenderWorkV1<'_>) -> Result<(), E>,
    ) -> Result<(), E> {
        self.tasks.push(Task::Value(value));
        self.drain(visitor)
    }
    fn drain(
        &mut self,
        visitor: &mut dyn FnMut(&dyn Wire, &mut RenderWorkV1<'_>) -> Result<(), E>,
    ) -> Result<(), E> {
        while let Some(task) = self.tasks.pop() {
            self.work.unit().map_err(|_| E::Limit)?;
            match task {
                Task::Raw(bytes) => self.bytes(bytes)?,
                Task::String(text) => self.string(text)?,
                Task::Field { name, bytes } => {
                    if self.output.is_some() {
                        self.string(name)?;
                    } else {
                        self.length = self
                            .length
                            .checked_add(bytes)
                            .filter(|length| *length <= self.limit)
                            .ok_or(E::Limit)?;
                    }
                }
                Task::RecordField { name, comma, .. } => {
                    if comma {
                        self.bytes(b",")?;
                    }
                    self.string(name)?;
                    self.bytes(b":")?;
                }
                Task::Unsigned(number) => self.decimal(number, false)?,
                Task::Editor(number) => {
                    self.decimal(u64::from(number.unsigned_abs()), number < 0)?
                }
                Task::Value(value) => {
                    visitor(value, self.work)?;
                    value.write(self)?;
                    while let Some(task) = self.pending.pop() {
                        self.work.unit().map_err(|_| E::Limit)?;
                        self.tasks.push(task);
                    }
                }
            }
        }
        Ok(())
    }
}
pub(in crate::semantic::target_resource) fn encode_record(
    fields: &[(&'static str, &dyn Wire)],
    limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<Vec<u8>, E> {
    let length = {
        let mut writer = Writer {
            tasks: Stack::new(),
            pending: Stack::new(),
            work,
            output: None,
            length: 0,
            limit,
        };
        writer.record(fields)?;
        while let Some(task) = writer.pending.pop() {
            writer.work.unit().map_err(|_| E::Limit)?;
            writer.tasks.push(task);
        }
        writer.drain(&mut |_, _| Ok(()))?;
        writer.length
    };
    let output = RenderBufferV1::new(length, limit, work).map_err(|_| E::Limit)?;
    let mut writer = Writer {
        tasks: Stack::new(),
        pending: Stack::new(),
        work,
        output: Some(output),
        length: 0,
        limit,
    };
    writer.record(fields)?;
    while let Some(task) = writer.pending.pop() {
        writer.work.unit().map_err(|_| E::Limit)?;
        writer.tasks.push(task);
    }
    writer.drain(&mut |_, _| Ok(()))?;
    writer
        .output
        .take()
        .ok_or(E::Encoding)?
        .finish(writer.work)
        .map_err(|_| E::Limit)
}
pub(in crate::semantic::target_resource) fn visit(
    value: &dyn Wire,
    limit: u64,
    work: &mut RenderWorkV1<'_>,
    visitor: &mut dyn FnMut(&dyn Wire, &mut RenderWorkV1<'_>) -> Result<(), E>,
) -> Result<(), E> {
    let mut writer = Writer {
        tasks: Stack::new(),
        pending: Stack::new(),
        work,
        output: None,
        length: 0,
        limit,
    };
    writer.run_visit(value, visitor)
}
pub(in crate::semantic::target_resource) fn measure(
    value: &dyn Wire,
    limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<usize, E> {
    let mut writer = Writer {
        tasks: Stack::new(),
        pending: Stack::new(),
        work,
        output: None,
        length: 0,
        limit,
    };
    writer.run(value)?;
    writer.work.poll().map_err(|_| E::Limit)?;
    usize::try_from(writer.length).map_err(|_| E::Limit)
}
pub(in crate::semantic::target_resource) fn encode(
    value: &dyn Wire,
    limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<Vec<u8>, E> {
    let mut sequence = sequence(value, limit, work)?;
    let length = sequence.exact_len(work)?;
    let mut output = RenderBufferV1::new(length, limit, work).map_err(|_| E::Limit)?;
    for byte in sequence.iter() {
        output.append(&[byte], limit, work).map_err(|_| E::Limit)?;
    }
    output.finish(work).map_err(|_| E::Limit)
}

/// Fully visit one independent typed value before exposing its canonical stream.
pub(in crate::semantic::target_resource) fn sequence<'a>(
    value: &'a dyn Wire,
    limit: u64,
    work: &mut RenderWorkV1<'_>,
) -> Result<super::super::wire_sequence::Sequence<'a>, E> {
    use super::super::wire_sequence::{Atom, Sequence};
    let mut writer = Writer {
        tasks: Stack::new(),
        pending: Stack::new(),
        work,
        output: None,
        length: 0,
        limit,
    };
    let mut sequence = Sequence::new(limit);
    writer.tasks.push(Task::Value(value));
    while let Some(task) = writer.tasks.pop() {
        writer.work.unit().map_err(|_| E::Limit)?;
        let atom = match task {
            Task::Raw(raw) => Atom::Raw(raw),
            Task::String(text) => Atom::Text(text),
            Task::Field { name, bytes } => Atom::Field { name, bytes },
            Task::RecordField { name, bytes, comma } => Atom::RecordField { name, bytes, comma },
            Task::Unsigned(value) => Atom::Unsigned(value),
            Task::Editor(value) => Atom::Editor(value),
            Task::Value(value) => {
                value.write_sequence(&mut writer)?;
                while let Some(task) = writer.pending.pop() {
                    writer.work.unit().map_err(|_| E::Limit)?;
                    writer.tasks.push(task);
                }
                continue;
            }
        };
        sequence.push(atom, writer.work)?;
    }
    Ok(sequence)
}
