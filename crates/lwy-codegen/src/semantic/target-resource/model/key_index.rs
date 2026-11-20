//! Canonical byte-key index with controlled comparisons and preadmitted capacity.
use super::super::TargetResourceReadErrorV1 as E;
use crate::semantic::render_control::RenderWorkV1;
pub(in crate::semantic::target_resource) struct KeyIndex<T> {
    entries: Vec<(Vec<u8>, T)>,
}
impl<T> KeyIndex<T> {
    pub(in crate::semantic::target_resource) fn empty() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
    pub(in crate::semantic::target_resource) fn new(capacity: usize) -> Result<Self, E> {
        let mut entries = Vec::new();
        entries.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
        Ok(Self { entries })
    }
    pub(in crate::semantic::target_resource) fn len(&self) -> usize {
        self.entries.len()
    }
    pub(in crate::semantic::target_resource) fn get(
        &self,
        key: &[u8],
        work: &mut RenderWorkV1<'_>,
    ) -> Result<Option<&T>, E> {
        for (candidate, value) in &self.entries {
            work.unit().map_err(|_| E::Limit)?;
            if work
                .compare_bytes(candidate, key)
                .map_err(|_| E::Limit)?
                .is_eq()
            {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }
    pub(in crate::semantic::target_resource) fn insert(
        &mut self,
        key: Vec<u8>,
        value: T,
        work: &mut RenderWorkV1<'_>,
    ) -> Result<(), E> {
        if self.get(&key, work)?.is_some() {
            return Err(E::DuplicateKey);
        }
        if self.entries.len() == self.entries.capacity() {
            return Err(E::Limit);
        }
        work.unit().map_err(|_| E::Limit)?;
        self.entries.push((key, value));
        Ok(())
    }
}
