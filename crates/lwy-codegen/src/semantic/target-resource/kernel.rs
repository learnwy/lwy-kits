//! Shared poll-bounded comparisons, ordering and exact DTO copies.
use super::{
    TargetResourceReadErrorV1 as E, wire::Wire, wire::codec::wire_parse,
    wire::codec::wire_read::Reader, wire::codec::wire_write,
};
use crate::semantic::{
    graph::Digest,
    render_control::{RenderBufferV1, RenderWorkV1, render_digest_v1},
};
mod limit_capture;
pub(in crate::semantic) mod internal_hasher;
pub(in crate::semantic::target_resource) mod internal_hasher_reader;
pub(in crate::semantic::target_resource) mod kernel_scope;
#[cfg(test)]
pub(in crate::semantic::target_resource) mod kernel_sort_tests;

pub(in crate::semantic) struct Kernel<'w, 'p> {
    pub(super) work: &'w mut RenderWorkV1<'p>,
    pub(super) bytes: u64,
}
impl Kernel<'_, '_> {
    /// Observe the original cumulative expenditure without lending its owner.
    pub(in crate::semantic) fn performed(&self) -> u64 {
        self.work.performed()
    }
    /// Read the current byte ceiling; consumers cannot replace or raise it.
    pub(in crate::semantic) fn byte_limit(&self) -> u64 {
        self.bytes
    }
    /// Only lower the current stage's byte ceiling.
    pub(in crate::semantic) fn limit_bytes(&mut self, bytes: u64) {
        self.bytes = self.bytes.min(bytes);
    }
    /// Bound a reservation on the existing meter without creating an allowance.
    pub(in crate::semantic) fn admit_items(&mut self, items: u64) -> Result<(), E> {
        self.work.admit_items(items).map_err(|_| E::Limit)
    }
    /// Compare actual bytes with the same bounded polling and meter.
    pub(in crate::semantic) fn compare_bytes(
        &mut self,
        left: &[u8],
        right: &[u8],
    ) -> Result<std::cmp::Ordering, E> {
        self.work.compare_bytes(left, right).map_err(|_| E::Limit)
    }
    /// Poll the original control; its exact terminal remains latched for the owner.
    pub(in crate::semantic) fn poll(&mut self) -> Result<(), E> {
        self.work.poll().map_err(|_| E::Limit)
    }
    /// Lower the original total ceiling without restoring any expenditure.
    pub(in crate::semantic) fn tighten_steps(&mut self, steps: u64) -> Result<(), E> {
        self.work.tighten_steps(steps).map_err(|_| E::Limit)
    }
    /// Reserve actual output storage under this stage's byte ceiling and original meter.
    pub(in crate::semantic) fn buffer(&mut self, bytes: u64) -> Result<RenderBufferV1, E> {
        RenderBufferV1::new(bytes, self.bytes, self.work).map_err(|_| E::Limit)
    }
    /// Append bytes through the existing counted buffer operation.
    pub(in crate::semantic) fn append(
        &mut self,
        buffer: &mut RenderBufferV1,
        bytes: &[u8],
    ) -> Result<(), E> {
        buffer
            .append(bytes, self.bytes, self.work)
            .map_err(|_| E::Limit)
    }
    /// Finish bytes after polling the original control.
    pub(in crate::semantic) fn finish(&mut self, buffer: RenderBufferV1) -> Result<Vec<u8>, E> {
        buffer.finish(self.work).map_err(|_| E::Limit)
    }
    /// Hash actual bytes using the existing controlled digest owner.
    pub(in crate::semantic) fn digest(&mut self, bytes: &[u8]) -> Result<Digest, E> {
        render_digest_v1(bytes, self.work).map_err(|_| E::Limit)
    }
    /// Decode with the existing parser/reader and retain its pre-admitted disposal storage.
    pub(in crate::semantic) fn decode_with_cleanup<T: Wire>(
        &mut self,
        bytes: &[u8],
    ) -> Result<(T, super::wire::Cleanup), E> {
        let document = wire_parse::parse(bytes, self.work)?;
        let mut reader = Reader::new(document, self.work)?;
        let value = reader.decode::<T>()?;
        Ok((value, reader.take_cleanup()))
    }
    /// Copy typed metadata through the same schema and guarded Reader, without
    /// serializing and parsing bytes that are already a closed typed value.
    pub(in crate::semantic) fn materialize_with_cleanup<T: Wire>(
        &mut self,
        value: &T,
    ) -> Result<(T, super::wire::Cleanup), E> {
        let document = super::wire::wire_materialize::materialize(value, self.bytes, self.work)?;
        let mut reader = Reader::new(document, self.work)?;
        let value = reader.decode::<T>()?;
        Ok((value, reader.take_cleanup()))
    }
    pub(in crate::semantic) fn unit(&mut self) -> Result<(), E> {
        self.work.unit().map_err(|_| E::Limit)
    }
    pub(in crate::semantic) fn key<T: Wire>(&mut self, value: &T) -> Result<Vec<u8>, E> {
        wire_write::encode(value, self.bytes, self.work)
    }
    /// Validate and measure the same canonical bytes without allocating their output.
    pub(in crate::semantic) fn encoded_len<T: Wire>(&mut self, value: &T) -> Result<usize, E> {
        wire_write::measure(value, self.bytes, self.work)
    }
    pub(in crate::semantic) fn equal<T: Wire>(&mut self, a: &T, b: &T) -> Result<bool, E> {
        super::wire::wire_compare::equal(a, b, self.bytes, self.work)
    }
    pub(in crate::semantic) fn copy<T: Wire>(&mut self, value: &T) -> Result<T, E> {
        let document = super::wire::wire_materialize::materialize(value, self.bytes, self.work)?;
        // Preserve encoding's final control check before Reader reconstruction.
        self.poll()?;
        Reader::new(document, self.work)?.decode::<T>()
    }
    pub(in crate::semantic) fn order<T, K: Wire>(
        &mut self,
        values: &[T],
        key: impl FnMut(&T) -> &K,
    ) -> Result<Vec<usize>, E> {
        Ok(self.ordered_keys(values, key)?.into_order())
    }
    pub(in crate::semantic) fn ordered_keys<'a, T, K: Wire>(
        &mut self,
        values: &'a [T],
        mut key: impl FnMut(&T) -> &K,
    ) -> Result<super::model::ordered_keys::OrderedKeys<'a, T>, E> {
        self.ordered_keys_by(values, |value, k| k.key(key(value)))
    }
    pub(in crate::semantic) fn ordered_keys_by<'a, T, X: From<E>>(
        &mut self,
        values: &'a [T],
        mut key: impl FnMut(&T, &mut Self) -> Result<Vec<u8>, X>,
    ) -> Result<super::model::ordered_keys::OrderedKeys<'a, T>, X> {
        self.work
            .admit_items(values.len() as u64)
            .map_err(|_| E::Limit)?;
        let mut keys = Vec::new();
        let mut indexes = Vec::new();
        keys.try_reserve_exact(values.len()).map_err(|_| E::Limit)?;
        indexes
            .try_reserve_exact(values.len())
            .map_err(|_| E::Limit)?;
        for (index, value) in values.iter().enumerate() {
            self.unit()?;
            keys.push(key(value, self)?);
            indexes.push(index);
            let mut at = indexes.len() - 1;
            while at > 0 {
                let order = self
                    .work
                    .compare_bytes(&keys[indexes[at - 1]], &keys[indexes[at]])
                    .map_err(|_| E::Limit)?;
                if order.is_eq() {
                    return Err(E::DuplicateKey.into());
                }
                if order.is_lt() {
                    break;
                }
                self.unit()?;
                indexes.swap(at - 1, at);
                at -= 1;
            }
        }
        Ok(super::model::ordered_keys::OrderedKeys::new(
            values, keys, indexes,
        ))
    }
    pub(in crate::semantic) fn canonical<T, K: Wire>(
        &mut self,
        values: &[T],
        key: impl FnMut(&T) -> &K,
    ) -> Result<(), E> {
        self.canonical_keys(values, key).map(drop)
    }
    pub(super) fn canonical_keys<'a, T, K: Wire>(
        &mut self,
        values: &'a [T],
        key: impl FnMut(&T) -> &K,
    ) -> Result<super::model::ordered_keys::OrderedKeys<'a, T>, E> {
        let keys = self.ordered_keys(values, key)?;
        for (expected, actual) in keys.order().iter().copied().enumerate() {
            self.unit()?;
            if expected != actual {
                return Err(E::Encoding);
            }
        }
        Ok(keys)
    }
    pub(in crate::semantic) fn sort<T, K: Wire>(
        &mut self,
        values: &mut [T],
        mut key: impl FnMut(&T) -> &K,
    ) -> Result<(), E> {
        self.work
            .admit_items(values.len() as u64)
            .map_err(|_| E::Limit)?;
        let mut keys = Vec::new();
        keys.try_reserve_exact(values.len()).map_err(|_| E::Limit)?;
        for value in values.iter() {
            keys.push(self.key(key(value))?);
        }
        self.sort_keyed_rows(values, &mut keys)?;
        for pair in keys.windows(2) {
            self.unit()?;
            if self.compare_bytes(&pair[0], &pair[1])?.is_eq() {
                return Err(E::DuplicateKey);
            }
        }
        Ok(())
    }
    /// Reorder actual rows with their already encoded keys, preserving multiplicity.
    /// Callers own the meaning of equal keys and use the original Work to encode them.
    pub(in crate::semantic) fn sort_keyed_rows<T>(
        &mut self,
        values: &mut [T],
        keys: &mut [Vec<u8>],
    ) -> Result<(), E> {
        if values.len() != keys.len() {
            return Err(E::Encoding);
        }
        // Heap ordering bounds comparisons for complete, long shared identities.
        // Only flat key buffers are allocated; every comparison and value move
        // remains controlled by this original work owner.
        let length = values.len();
        for root in (0..length / 2).rev() {
            self.unit()?;
            self.sift(values, keys, root, length)?;
        }
        for end in (1..length).rev() {
            self.unit()?;
            keys.swap(0, end);
            values.swap(0, end);
            self.sift(values, keys, 0, end)?;
        }
        Ok(())
    }
    fn sift<T>(
        &mut self,
        values: &mut [T],
        keys: &mut [Vec<u8>],
        mut root: usize,
        end: usize,
    ) -> Result<(), E> {
        while root < end / 2 {
            self.unit()?;
            let mut child = root * 2 + 1;
            if child + 1 < end && self.compare_bytes(&keys[child], &keys[child + 1])?.is_lt() {
                child += 1;
            }
            if !self.compare_bytes(&keys[root], &keys[child])?.is_lt() {
                break;
            }
            self.unit()?;
            keys.swap(root, child);
            values.swap(root, child);
            root = child;
        }
        Ok(())
    }
    pub(in crate::semantic) fn find<'a, T, K: Wire>(
        &mut self,
        values: &'a [T],
        expected: &K,
        mut key: impl FnMut(&T) -> &K,
    ) -> Result<Option<&'a T>, E> {
        for value in values {
            self.unit()?;
            if self.equal(key(value), expected)? {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }
    pub(in crate::semantic) fn contains<T: Wire>(
        &mut self,
        values: &[T],
        expected: &T,
    ) -> Result<bool, E> {
        Ok(self.find(values, expected, |value| value)?.is_some())
    }
    pub(in crate::semantic) fn path(&mut self, path: &str) -> Result<(), E> {
        if path.is_empty() {
            return Err(E::Integrity);
        }
        let mut start = 0;
        for (index, byte) in path.bytes().enumerate() {
            self.unit()?;
            if byte != b'/' {
                continue;
            }
            self.path_component(&path[start..index])?;
            start = index + 1;
        }
        self.path_component(&path[start..])
    }
    fn path_component(&mut self, component: &str) -> Result<(), E> {
        self.unit()?;
        if component.is_empty()
            || component == "."
            || component == ".."
            || component.ends_with(['.', ' '])
        {
            return Err(E::Integrity);
        }
        let mut stem = [0u8; 4];
        let mut length = 0;
        for byte in component.bytes() {
            self.unit()?;
            if byte < 32 || b"\\:\0<>\"|?*".contains(&byte) {
                return Err(E::Integrity);
            }
        }
        let mut scalars = component.chars();
        loop {
            self.unit()?;
            let Some(scalar) = scalars.next() else {
                break;
            };
            if scalar.is_control() {
                return Err(E::Integrity);
            }
        }
        for byte in component.bytes().take_while(|b| *b != b'.') {
            self.unit()?;
            if length < 4 {
                stem[length] = byte.to_ascii_uppercase();
            }
            length += 1;
        }
        if (length == 3
            && [&b"CON"[..], &b"PRN"[..], &b"AUX"[..], &b"NUL"[..]].contains(&&stem[..3]))
            || (length == 4
                && (&stem[..3] == b"COM" || &stem[..3] == b"LPT")
                && (b'1'..=b'9').contains(&stem[3]))
        {
            return Err(E::Integrity);
        }
        Ok(())
    }
    /// Unicode lowercase collision key; both expansion sizing and byte copies are controlled.
    pub(in crate::semantic) fn path_key(&mut self, path: &str) -> Result<Vec<u8>, E> {
        let mut length = 0u64;
        let mut scalars = path.chars();
        loop {
            self.unit()?;
            let Some(scalar) = scalars.next() else {
                break;
            };
            for lower in scalar.to_lowercase() {
                self.unit()?;
                length = length
                    .checked_add(lower.len_utf8() as u64)
                    .ok_or(E::Limit)?;
            }
        }
        let mut output =
            crate::semantic::render_control::RenderBufferV1::new(length, self.bytes, self.work)
                .map_err(|_| E::Limit)?;
        let mut scalars = path.chars();
        loop {
            self.unit()?;
            let Some(scalar) = scalars.next() else {
                break;
            };
            for lower in scalar.to_lowercase() {
                self.unit()?;
                let mut encoded = [0; 4];
                let bytes = lower.encode_utf8(&mut encoded).as_bytes();
                output
                    .append(bytes, self.bytes, self.work)
                    .map_err(|_| E::Limit)?;
            }
        }
        output.finish(self.work).map_err(|_| E::Limit)
    }
    pub(in crate::semantic) fn ident(&mut self, value: &str) -> Result<(), E> {
        if value.is_empty() || value == "_" {
            return Err(E::GraphInvalid);
        }
        for (index, byte) in value.bytes().enumerate() {
            self.unit()?;
            if !(byte == b'_'
                || byte.is_ascii_alphabetic()
                || (index != 0 && byte.is_ascii_digit()))
            {
                return Err(E::GraphInvalid);
            }
        }
        Ok(())
    }
}
