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
mod tests {
    use super::*;
    use crate::semantic::render_control::*;
    use std::cell::Cell;
    #[test]
    fn validated_matching_latches_control_during_cached_lookup() {
        struct Continue;
        impl RenderControlProbeV1 for Continue {
            fn poll(&self) -> RenderControlStateV1 {
                RenderControlStateV1::Continue
            }
        }
        struct Probe<'a> {
            units: &'a Cell<u64>,
            threshold: u64,
            state: RenderControlStateV1,
        }
        impl RenderControlProbeV1 for Probe<'_> {
            fn poll(&self) -> RenderControlStateV1 {
                if self.units.get() >= self.threshold {
                    self.state
                } else {
                    RenderControlStateV1::Continue
                }
            }
        }
        let values = vec!["a".to_string(), "b".to_string()];
        let units = Cell::new(0);
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &Continue,
                max_work_between_polls: 1,
            },
            1_000_000,
        )
        .unwrap();
        work.count_units(&units);
        let mut k = Kernel {
            work: &mut work,
            bytes: 1_000_000,
        };
        drop(k.ordered_keys(&values, |v| v).unwrap());
        let threshold = units.get() + 1;
        for state in [
            RenderControlStateV1::Cancelled,
            RenderControlStateV1::Invalidated,
        ] {
            units.set(0);
            let probe = Probe {
                units: &units,
                threshold,
                state,
            };
            let mut work = RenderWorkV1::new(
                SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: 1,
                },
                1_000_000,
            )
            .unwrap();
            work.count_units(&units);
            let mut k = Kernel {
                work: &mut work,
                bytes: 1_000_000,
            };
            let cache = k.ordered_keys(&values, |v| v).unwrap();
            assert!(matches!(cache.find(cache.key(0), &mut k), Err(E::Limit)));
            assert!(matches!(
                (state, k.work.poll()),
                (
                    RenderControlStateV1::Cancelled,
                    Err(SourceTypeRenderErrorV1::Cancelled)
                ) | (
                    RenderControlStateV1::Invalidated,
                    Err(SourceTypeRenderErrorV1::Invalidated)
                )
            ));
        }
    }
}
