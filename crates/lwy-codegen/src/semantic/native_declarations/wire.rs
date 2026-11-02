//! Direct closed decoding. Every byte/name visit uses the original request owner.
use super::{catalogue::*, ids::*, model::*};
use crate::semantic::{graph::Digest, target_resource::SourceTargetWorkV1};
use CNativeDeclarationErrorV1 as E;
pub(super) struct Resource {
    pub functions: Vec<CNativeFunctionV1>,
    pub callbacks: Vec<CNativeCallbackV1>,
    pub types: Vec<CNativeTypeV1>,
    pub headers: Vec<(HeaderId, Digest)>,
    pub version: String,
}
pub(super) struct Reader<'a, 'w, 'r, 'c> {
    bytes: &'a [u8],
    cursor: usize,
    pub work: &'w mut SourceTargetWorkV1<'r, 'c>,
}
impl<'a, 'w, 'r, 'c> Reader<'a, 'w, 'r, 'c> {
    fn byte(&mut self) -> Result<u8, E> {
        super::admission::unit(self.work)?;
        let byte = *self.bytes.get(self.cursor).ok_or(E::Malformed)?;
        self.cursor += 1;
        Ok(byte)
    }
    fn token(&mut self, byte: u8) -> Result<(), E> {
        if self.byte()? == byte {
            Ok(())
        } else {
            Err(E::NonCanonical)
        }
    }
    fn text(&mut self) -> Result<&'a str, E> {
        self.token(b'"')?;
        let start = self.cursor;
        loop {
            let byte = self.byte()?;
            if byte == b'"' {
                break;
            }
            if !(0x20..=0x7e).contains(&byte) || byte == b'\\' {
                return Err(E::NonCanonical);
            }
            if self.cursor - start > 128 {
                return Err(E::Limit);
            }
        }
        std::str::from_utf8(&self.bytes[start..self.cursor - 1]).map_err(|_| E::NonCanonical)
    }
    fn eq(&mut self, a: &[u8], b: &[u8]) -> Result<bool, E> {
        self.work
            .compare_bytes(a, b)
            .map(|o| o.is_eq())
            .map_err(super::admission::mapped)
    }
    fn field(&mut self, name: &str, first: bool) -> Result<(), E> {
        if !first {
            self.token(b',')?;
        }
        let actual = self.text()?;
        if !self.eq(actual.as_bytes(), name.as_bytes())? {
            return Err(E::Malformed);
        }
        self.token(b':')
    }
    fn literal(&mut self, value: &[u8]) -> Result<(), E> {
        for byte in value {
            self.token(*byte)?;
        }
        Ok(())
    }
    fn number(&mut self) -> Result<u32, E> {
        let mut value = 0u32;
        let start = self.cursor;
        while self.bytes.get(self.cursor).is_some_and(u8::is_ascii_digit) {
            if self.cursor > start && self.bytes[start] == b'0' {
                return Err(E::NonCanonical);
            }
            let digit = self.byte()? - b'0';
            value = value
                .checked_mul(10)
                .and_then(|v| v.checked_add(u32::from(digit)))
                .ok_or(E::Malformed)?;
        }
        if self.cursor == start {
            return Err(E::Malformed);
        }
        Ok(value)
    }
    fn boolean(&mut self) -> Result<bool, E> {
        if self.bytes.get(self.cursor) == Some(&b't') {
            self.literal(b"true")?;
            Ok(true)
        } else {
            self.literal(b"false")?;
            Ok(false)
        }
    }
    fn array<T>(
        &mut self,
        max: usize,
        mut read: impl FnMut(&mut Self) -> Result<T, E>,
    ) -> Result<Vec<T>, E> {
        self.token(b'[')?;
        let mut values = Vec::new();
        if self.bytes.get(self.cursor) != Some(&b']') {
            loop {
                if values.len() == max {
                    return Err(E::Limit);
                }
                self.work
                    .admit_items((values.len() + 1) as u64)
                    .map_err(super::admission::mapped)?;
                for _ in 0..values.len() {
                    super::admission::unit(self.work)?;
                }
                values.try_reserve_exact(1).map_err(|_| E::Limit)?;
                values.push(read(self)?);
                if self.bytes.get(self.cursor) != Some(&b',') {
                    break;
                }
                self.token(b',')?;
            }
        }
        self.token(b']')?;
        Ok(values)
    }
    fn enum_id<T: Copy>(
        &mut self,
        all: &[T],
        spelling: impl Fn(T) -> &'static str,
    ) -> Result<T, E> {
        let actual = self.text()?;
        for id in all {
            if self.eq(actual.as_bytes(), spelling(*id).as_bytes())? {
                return Ok(*id);
            }
        }
        Err(E::UnexpectedDeclaration)
    }
    fn header(&mut self) -> Result<HeaderId, E> {
        self.enum_id(HeaderId::ALL, HeaderId::spelling)
    }
    fn base(&mut self) -> Result<CNativeBaseV1, E> {
        let text = self.text()?;
        for (name, base) in [
            ("void", CNativeBaseV1::Void),
            ("bool", CNativeBaseV1::Bool),
            ("size_t", CNativeBaseV1::Size),
            ("uint32_t", CNativeBaseV1::U32),
            ("uint64_t", CNativeBaseV1::U64),
        ] {
            if self.eq(text.as_bytes(), name.as_bytes())? {
                return Ok(base);
            }
        }
        for id in NativeTypeId::ALL {
            if self.eq(text.as_bytes(), id.spelling().as_bytes())? {
                return Ok(CNativeBaseV1::Nominal(*id));
            }
        }
        for id in [
            CallbackId::Resume,
            CallbackId::Allocate,
            CallbackId::Deallocate,
        ] {
            if self.eq(text.as_bytes(), id.spelling().as_bytes())? {
                return Ok(CNativeBaseV1::Callback(id));
            }
        }
        Err(E::UnknownType)
    }
    fn reference(&mut self) -> Result<CNativeTypeRefV1, E> {
        self.token(b'{')?;
        self.field("base", true)?;
        let base = self.base()?;
        self.field("base_const", false)?;
        let base_const = self.boolean()?;
        self.field("pointers", false)?;
        let pointers = self.array(2, |r| match r.text()? {
            "mutable" => Ok(CNativePointerCvV1::Mutable),
            "const" => Ok(CNativePointerCvV1::Const),
            _ => Err(E::Malformed),
        })?;
        self.token(b'}')?;
        Ok(CNativeTypeRefV1 {
            base,
            base_const,
            pointers,
        })
    }
    fn prototype(&mut self) -> Result<CNativePrototypeV1, E> {
        self.token(b'{')?;
        self.field("parameters", true)?;
        let parameters = self.array(8, Self::reference)?;
        self.field("result", false)?;
        let result = self.reference()?;
        self.token(b'}')?;
        Ok(CNativePrototypeV1 { parameters, result })
    }
    fn check_proto(&mut self, actual: &CNativePrototypeV1, expected: Prototype) -> Result<(), E> {
        if actual.parameters.len() != expected.parameters.len() {
            return Err(E::NativePrototypeMismatch);
        }
        for (a, b) in actual
            .parameters
            .iter()
            .chain([&actual.result])
            .zip(expected.parameters.iter().chain([&expected.result]))
        {
            super::admission::unit(self.work)?;
            if a.base != b.base
                || a.base_const != b.base_const
                || a.pointers.as_slice() != b.pointers
            {
                return Err(E::NativePrototypeMismatch);
            }
        }
        Ok(())
    }
}
mod rows;
pub(super) fn parse(bytes: &[u8], work: &mut SourceTargetWorkV1<'_, '_>) -> Result<Resource, E> {
    if bytes.len() > 2_097_152 {
        return Err(E::Limit);
    }
    // Preflight nesting and canonical lexical constraints before typed allocation.
    let mut depth = 0u32;
    let mut string = false;
    for byte in bytes {
        super::admission::unit(work)?;
        if *byte == b'"' {
            string = !string;
        } else if !string {
            match byte {
                b'{' | b'[' => {
                    depth += 1;
                    if depth > 16 {
                        return Err(E::Limit);
                    }
                }
                b'}' | b']' => {
                    depth = depth.checked_sub(1).ok_or(E::Malformed)?;
                }
                _ => {}
            }
        }
        if !byte.is_ascii() || *byte == b'\\' {
            return Err(E::NonCanonical);
        }
    }
    if depth != 0 || string {
        return Err(E::Malformed);
    }
    Reader {
        bytes,
        cursor: 0,
        work,
    }
    .resource()
}
