//! One immutable metadata table and a lazy, fallible ordinal permutation.
use crate::semantic::{
    graph::OriginId,
    request::{OriginEntry, OriginTable},
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
use std::{cell::OnceCell, cmp::Ordering};

pub(in crate::semantic::target_binding_plan) struct Origins<'a> {
    table: &'a OriginTable,
    order: OnceCell<Vec<usize>>,
}
impl<'a> Origins<'a> {
    pub(in crate::semantic::target_binding_plan) fn new(table: &'a OriginTable) -> Self {
        Self {
            table,
            order: OnceCell::new(),
        }
    }
    pub(in crate::semantic::target_binding_plan) fn table(&self) -> &'a OriginTable {
        self.table
    }

    pub(in crate::semantic::target_binding_plan) fn find(
        &self,
        id: OriginId,
        k: &mut Kernel<'_, '_>,
    ) -> Result<Option<&'a OriginEntry>, E> {
        // OriginId is exactly a u64 newtype; Wire is injective quoted decimal,
        // at most20digits+2quotes. Smaller bounds retain LEFT/RIGHT validation
        // and the exact first visited overlong value through the old reader.
        if k.byte_limit() < 22 {
            return k.find(&self.table.entries, &id, |entry| &entry.id);
        }
        let order = match self.order.get() {
            Some(order) => order,
            None => {
                let built = self.build(k)?;
                self.order.get_or_init(|| built)
            }
        };
        let mut low = 0;
        let mut high = order.len();
        while low < high {
            k.unit()?; // One bounded scalar comparison, with original polls.
            let middle = low + (high - low) / 2;
            if self.table.entries[order[middle]].id < id {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let Some(position) = order.get(low) else {
            return Ok(None);
        };
        k.unit()?;
        let entry = &self.table.entries[*position];
        Ok((entry.id == id).then_some(entry))
    }
    fn build(&self, k: &mut Kernel<'_, '_>) -> Result<Vec<usize>, E> {
        let length = self.table.entries.len();
        k.admit_items(length as u64)?;
        let mut order = Vec::new();
        order.try_reserve_exact(length).map_err(|_| E::Limit)?;
        for position in 0..length {
            k.unit()?;
            order.push(position);
        }
        for root in (0..length / 2).rev() {
            k.unit()?;
            self.sift(&mut order, root, length, k)?;
        }
        for end in (1..length).rev() {
            k.unit()?;
            order.swap(0, end);
            self.sift(&mut order, 0, end, k)?;
        }
        Ok(order)
    }
    fn less(&self, left: usize, right: usize, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
        k.unit()?;
        match self.table.entries[left]
            .id
            .cmp(&self.table.entries[right].id)
        {
            Ordering::Less => Ok(true),
            Ordering::Greater => Ok(false),
            Ordering::Equal => {
                k.unit()?;
                Ok(left < right) // Preserve first-match even for duplicate IDs.
            }
        }
    }
    fn sift(
        &self,
        order: &mut [usize],
        mut root: usize,
        end: usize,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        while root < end / 2 {
            k.unit()?;
            let mut child = root * 2 + 1;
            if child + 1 < end && self.less(order[child], order[child + 1], k)? {
                child += 1;
            }
            if !self.less(order[root], order[child], k)? {
                break;
            }
            k.unit()?;
            order.swap(root, child);
            root = child;
        }
        Ok(())
    }
}
impl std::ops::Deref for Origins<'_> {
    type Target = OriginTable;
    fn deref(&self) -> &Self::Target {
        self.table
    }
}

#[cfg(test)]
mod tests;
