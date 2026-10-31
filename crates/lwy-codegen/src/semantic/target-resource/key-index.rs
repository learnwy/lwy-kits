//! Canonical byte-key index with controlled comparisons and preadmitted capacity.
use super::TargetResourceReadErrorV1 as E;
use crate::semantic::render_control::RenderWorkV1;
pub(super) struct KeyIndex<T> {
    entries: Vec<(Vec<u8>, T)>,
}
impl<T> KeyIndex<T> {
    pub(super) fn empty() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
    pub(super) fn new(capacity: usize) -> Result<Self, E> {
        let mut entries = Vec::new();
        entries.try_reserve_exact(capacity).map_err(|_| E::Limit)?;
        Ok(Self { entries })
    }
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }
    pub(super) fn get(&self, key: &[u8], work: &mut RenderWorkV1<'_>) -> Result<Option<&T>, E> {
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
    pub(super) fn insert(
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
