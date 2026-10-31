//! Iterative closed wire writer, shared by resources and canonical key encoding.
use super::{TargetResourceReadErrorV1 as E, wire::Wire, wire_stack::Stack};
use crate::semantic::render_control::{RenderBufferV1, RenderWorkV1};
pub(super) enum Task<'a> {
    Raw(&'static [u8]),
    String(&'a str),
    Value(&'a dyn Wire),
    Unsigned(u64),
    Editor(i32),
}
pub(in crate::semantic) struct Writer<'a, 'w, 'p> {
    tasks: Stack<Task<'a>>,
    pending: Stack<Task<'a>>,
    work: &'w mut RenderWorkV1<'p>,
    output: Option<RenderBufferV1>,
    length: u64,
    limit: u64,
}
impl<'a, 'w, 'p> Writer<'a, 'w, 'p> {
    pub(super) fn unit(&mut self) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)
    }
    fn bytes(&mut self, bytes: &[u8]) -> Result<(), E> {
        let Some(length) = self.length.checked_add(bytes.len() as u64) else {
            return Err(E::Limit);
        };
        if length > self.limit {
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
    pub(super) fn raw(&mut self, value: &'static [u8]) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Raw(value));
        Ok(())
    }
    pub(super) fn text(&mut self, value: &'a str) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::String(value));
        Ok(())
    }
    pub(super) fn value(&mut self, value: &'a dyn Wire) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Value(value));
        Ok(())
    }
    pub(super) fn unsigned(&mut self, value: u64) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Unsigned(value));
        Ok(())
    }
    pub(super) fn editor(&mut self, value: i32) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)?;
        self.pending.push(Task::Editor(value));
        Ok(())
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
pub(super) fn encode_record(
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
pub(super) fn visit(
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
pub(super) fn encode(
    value: &dyn Wire,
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
        writer.run(value)?;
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
    writer.run(value)?;
    writer
        .output
        .take()
        .ok_or(E::Encoding)?
        .finish(writer.work)
        .map_err(|_| E::Limit)
}
