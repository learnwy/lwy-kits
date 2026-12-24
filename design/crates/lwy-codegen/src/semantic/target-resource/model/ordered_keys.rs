//! Validated canonical keys retain their immutable input and sorted permutation.
use super::super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
pub(in crate::semantic) struct OrderedKeys<'a, T> {
    values: &'a [T],
    keys: Vec<Vec<u8>>,
    order: Vec<usize>,
}
impl<'a, T> OrderedKeys<'a, T> {
    pub(in crate::semantic::target_resource) fn new(
        values: &'a [T],
        keys: Vec<Vec<u8>>,
        order: Vec<usize>,
    ) -> Self {
        Self {
            values,
            keys,
            order,
        }
    }
    pub(in crate::semantic::target_resource) fn into_order(self) -> Vec<usize> {
        self.order
    }
    pub(in crate::semantic::target_resource) fn values(&self) -> &'a [T] {
        self.values
    }
    pub(in crate::semantic::target_resource) fn order(&self) -> &[usize] {
        &self.order
    }
    pub(in crate::semantic) fn key(&self, row: usize) -> &[u8] {
        &self.keys[row]
    }
    pub(in crate::semantic) fn find(
        &self,
        key: &[u8],
        k: &mut Kernel<'_, '_>,
    ) -> Result<Option<&'a T>, E> {
        Ok(self.find_index(key, k)?.map(|row| &self.values[row]))
    }
    pub(in crate::semantic::target_resource) fn find_index(
        &self,
        key: &[u8],
        k: &mut Kernel<'_, '_>,
    ) -> Result<Option<usize>, E> {
        let mut start = 0;
        let mut end = self.order.len();
        while start < end {
            k.unit()?;
            let middle = start + (end - start) / 2;
            let row = self.order[middle];
            match k.compare_bytes(&self.keys[row], key)? {
                std::cmp::Ordering::Less => start = middle + 1,
                std::cmp::Ordering::Greater => end = middle,
                std::cmp::Ordering::Equal => return Ok(Some(row)),
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
