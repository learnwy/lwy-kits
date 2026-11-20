//! Iterative typed reconstruction from the flat tape.
use super::super::super::TargetResourceReadErrorV1 as E;
use super::super::wire::{Cleanup, Wire};
use super::{
    wire_parse::{Document, Kind},
    wire_stack::Stack,
};
use crate::semantic::render_control::RenderWorkV1;
use std::any::Any;
pub(in crate::semantic::target_resource) trait Stored {
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
    fn dispose(self: Box<Self>, cleanup: &mut Cleanup);
}
impl<T: Wire + 'static> Stored for T {
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn dispose(self: Box<Self>, cleanup: &mut Cleanup) {
        (*self).discard(cleanup);
    }
}
type Task = Box<dyn FnOnce(&mut Reader<'_, '_>) -> Result<(), E>>;
pub(in crate::semantic) struct Reader<'w, 'p> {
    document: Document,
    slots: Vec<Option<Box<dyn Stored>>>,
    tasks: Stack<Task>,
    pub(in crate::semantic::target_resource) work: &'w mut RenderWorkV1<'p>,
    pub(in crate::semantic::target_resource) cleanup: Cleanup,
}
impl<'w, 'p> Reader<'w, 'p> {
    pub(in crate::semantic) fn take_cleanup(&mut self) -> Cleanup {
        std::mem::replace(&mut self.cleanup, Cleanup::empty())
    }
    pub(in crate::semantic) fn new(
        document: Document,
        work: &'w mut RenderWorkV1<'p>,
    ) -> Result<Self, E> {
        let count = document.tokens.len().checked_mul(2).ok_or(E::Limit)?;
        let mut slots = Vec::new();
        slots.try_reserve_exact(count).map_err(|_| E::Limit)?;
        let cleanup = Cleanup::new(count)?;
        Ok(Self {
            document,
            slots,
            tasks: Stack::new(),
            work,
            cleanup,
        })
    }
    pub(in crate::semantic) fn schedule<T: Wire + 'static>(
        &mut self,
        node: usize,
        pending: &mut Stack<Task>,
    ) -> Result<usize, E> {
        self.work.unit().map_err(|_| E::Limit)?;
        if self.slots.len() == self.slots.capacity() {
            let capacity = self.slots.capacity() as u64;
            self.work
                .note_resource_bound("reader_slots", capacity + 1, capacity);
            return Err(E::Limit);
        }
        let slot = self.slots.len();
        self.slots.push(None);
        pending.push(Box::new(move |reader| T::read(reader, node, slot)));
        Ok(slot)
    }
    pub(in crate::semantic) fn group(
        &mut self,
        pending: &mut Stack<Task>,
        finish: impl FnOnce(&mut Reader<'_, '_>) -> Result<(), E> + 'static,
    ) -> Result<(), E> {
        self.tasks.push(Box::new(finish));
        while let Some(task) = pending.pop() {
            self.work.unit().map_err(|_| E::Limit)?;
            self.tasks.push(task);
        }
        Ok(())
    }
    pub(in crate::semantic) fn store<T: Wire + 'static>(
        &mut self,
        slot: usize,
        value: T,
    ) -> Result<(), E> {
        if self.work.unit().is_err() {
            value.discard(&mut self.cleanup);
            return Err(E::Limit);
        }
        let destination = self.slots.get_mut(slot).ok_or(E::Encoding)?;
        if destination.is_some() {
            value.discard(&mut self.cleanup);
            return Err(E::Encoding);
        }
        *destination = Some(Box::new(value));
        Ok(())
    }
    pub(in crate::semantic) fn take<T: Wire + 'static>(&mut self, slot: usize) -> Result<T, E> {
        self.slots
            .get_mut(slot)
            .and_then(Option::take)
            .ok_or(E::Encoding)?
            .into_any()
            .downcast::<T>()
            .map(|value| *value)
            .map_err(|_| E::Encoding)
    }
    pub(in crate::semantic::target_resource) fn is_null(&self, node: usize) -> bool {
        matches!(
            self.document.tokens.get(node).map(|token| &token.kind),
            Some(Kind::Null)
        )
    }
    pub(in crate::semantic::target_resource) fn text(&mut self, node: usize) -> Result<String, E> {
        self.work.unit().map_err(|_| E::Limit)?;
        match &mut self.document.tokens.get_mut(node).ok_or(E::Encoding)?.kind {
            Kind::Text(value) => Ok(std::mem::take(value)),
            _ => Err(E::Encoding),
        }
    }
    pub(in crate::semantic::target_resource) fn boolean(&mut self, node: usize) -> Result<bool, E> {
        self.work.unit().map_err(|_| E::Limit)?;
        match self.document.tokens.get(node).map(|token| &token.kind) {
            Some(Kind::Bool(value)) => Ok(*value),
            _ => Err(E::Encoding),
        }
    }
    pub(in crate::semantic::target_resource) fn children(
        &mut self,
        node: usize,
        object: bool,
    ) -> Result<Vec<usize>, E> {
        let token = self.document.tokens.get(node).ok_or(E::Encoding)?;
        if !matches!(
            (&token.kind, object),
            (Kind::Object, true) | (Kind::Array, false)
        ) {
            return Err(E::Encoding);
        }
        let end = token.end;
        let mut count = 0usize;
        let mut cursor = node + 1;
        while cursor < end {
            self.work.unit().map_err(|_| E::Limit)?;
            count = count.checked_add(1).ok_or(E::Limit)?;
            cursor = self
                .document
                .tokens
                .get(cursor)
                .ok_or(E::Encoding)?
                .end
                .checked_add(1)
                .ok_or(E::Limit)?;
        }
        if cursor != end {
            return Err(E::Encoding);
        }
        let mut values = Vec::new();
        values.try_reserve_exact(count).map_err(|_| E::Limit)?;
        cursor = node + 1;
        while cursor < end {
            self.work.unit().map_err(|_| E::Limit)?;
            values.push(cursor);
            cursor = self.document.tokens[cursor].end + 1;
        }
        Ok(values)
    }
    pub(in crate::semantic) fn record(
        &mut self,
        node: usize,
        fields: &[&str],
    ) -> Result<Vec<usize>, E> {
        let children = self.children(node, true)?;
        if children.len() != fields.len().checked_mul(2).ok_or(E::Limit)? {
            return Err(E::Encoding);
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(fields.len())
            .map_err(|_| E::Limit)?;
        for (pair, name) in children.chunks_exact(2).zip(fields) {
            let name = name.strip_prefix("r#").unwrap_or(name);
            let equal = match self.document.tokens.get(pair[0]).map(|token| &token.kind) {
                Some(Kind::StaticField(actual)) => {
                    // Match the original text-node observation, then compare
                    // the actual schema key. No pointer/alias shortcut.
                    self.work.unit().map_err(|_| E::Limit)?;
                    self.work
                        .compare_bytes(actual.as_bytes(), name.as_bytes())
                        .map_err(|_| E::Limit)?
                        .is_eq()
                }
                _ => {
                    let actual = self.text(pair[0])?;
                    self.work
                        .compare_bytes(actual.as_bytes(), name.as_bytes())
                        .map_err(|_| E::Limit)?
                        .is_eq()
                }
            };
            if !equal {
                return Err(E::Encoding);
            }
            values.push(pair[1]);
        }
        Ok(values)
    }
    pub(in crate::semantic) fn variant(&mut self, node: usize) -> Result<(String, Vec<usize>), E> {
        let fields = self.record(node, &["tag", "fields"])?;
        Ok((self.text(fields[0])?, self.children(fields[1], false)?))
    }
    pub(in crate::semantic::target_resource) fn unsigned(
        &mut self,
        node: usize,
        maximum: u64,
    ) -> Result<u64, E> {
        let text = self.text(node)?;
        if text.is_empty() || (text.len() > 1 && text.as_bytes()[0] == b'0') {
            return Err(E::Encoding);
        }
        let mut value = 0u64;
        for byte in text.bytes() {
            self.work.unit().map_err(|_| E::Limit)?;
            if !byte.is_ascii_digit() {
                return Err(E::Encoding);
            }
            value = value
                .checked_mul(10)
                .and_then(|value| value.checked_add(u64::from(byte - b'0')))
                .filter(|value| *value <= maximum)
                .ok_or(E::Encoding)?;
        }
        Ok(value)
    }
    pub(in crate::semantic::target_resource) fn editor(&mut self, node: usize) -> Result<i32, E> {
        let text = self.text(node)?;
        let (negative, digits) = match text.strip_prefix('-') {
            Some(digits) => (true, digits),
            None => (false, text.as_str()),
        };
        if digits.is_empty()
            || (digits.len() > 1 && digits.as_bytes()[0] == b'0')
            || (negative && digits == "0")
        {
            return Err(E::Encoding);
        }
        let mut magnitude = 0u64;
        for byte in digits.bytes() {
            self.work.unit().map_err(|_| E::Limit)?;
            if !byte.is_ascii_digit() {
                return Err(E::Encoding);
            }
            magnitude = magnitude
                .checked_mul(10)
                .and_then(|value| value.checked_add(u64::from(byte - b'0')))
                .ok_or(E::Encoding)?;
        }
        let signed = if negative {
            -(i64::try_from(magnitude).map_err(|_| E::Encoding)?)
        } else {
            i64::try_from(magnitude).map_err(|_| E::Encoding)?
        };
        i32::try_from(signed).map_err(|_| E::Encoding)
    }
    pub(in crate::semantic) fn decode<T: Wire + 'static>(&mut self) -> Result<T, E> {
        let mut pending = Stack::new();
        let root = self.schedule::<T>(0, &mut pending)?;
        while let Some(task) = pending.pop() {
            self.tasks.push(task);
        }
        while let Some(task) = self.tasks.pop() {
            self.work.unit().map_err(|_| E::Limit)?;
            task(self)?;
        }
        self.take(root)
    }
}
impl Drop for Reader<'_, '_> {
    fn drop(&mut self) {
        for slot in &mut self.slots {
            if let Some(value) = slot.take() {
                value.dispose(&mut self.cleanup);
            }
        }
    }
}
