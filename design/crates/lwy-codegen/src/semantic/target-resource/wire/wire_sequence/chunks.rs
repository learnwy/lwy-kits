//! Bounded atom pages avoid recopying every previous atom on growth.
use super::{Atom, E};
use crate::semantic::render_control::RenderWorkV1;

pub(super) const PAGE_ITEMS: usize = 128;

pub(super) type Iter<'s, 'a> = std::iter::Flatten<std::slice::Iter<'s, Vec<Atom<'a>>>>;

pub(super) struct Chunks<'a> {
    pages: Vec<Vec<Atom<'a>>>,
}
impl<'a> Chunks<'a> {
    pub(super) fn new() -> Self {
        Self { pages: Vec::new() }
    }
    pub(super) fn push(&mut self, atom: Atom<'a>, work: &mut RenderWorkV1<'_>) -> Result<(), E> {
        if self
            .pages
            .last()
            .is_none_or(|page| page.len() == PAGE_ITEMS)
        {
            // One bounded allocation; descriptor relocations are still metered.
            work.unit().map_err(|_| E::Limit)?;
            if self.pages.len() == self.pages.capacity() {
                for _ in &self.pages {
                    work.unit().map_err(|_| E::Limit)?;
                }
            }
            self.pages.try_reserve(1).map_err(|_| E::Limit)?;
            let mut page = Vec::new();
            page.try_reserve_exact(PAGE_ITEMS).map_err(|_| E::Limit)?;
            self.pages.push(page);
        }
        // Every page is reserved for PAGE_ITEMS before it is installed.
        self.pages.last_mut().expect("installed page").push(atom);
        Ok(())
    }
    pub(super) fn iter(&self) -> Iter<'_, 'a> {
        self.pages.iter().flatten()
    }
}
