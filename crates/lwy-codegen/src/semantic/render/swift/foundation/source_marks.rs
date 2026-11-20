//! Extra source mappings for owner glue and Library declarations, without fake symbols.
use super::text::Text;
use crate::semantic::{
    graph::OriginId,
    request::MappingRole,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};
pub(in crate::semantic::render::swift) struct Fragment {
    pub origin: OriginId,
    pub start: u64,
    pub end: u64,
    pub role: MappingRole,
}
#[derive(Default)]
pub(in crate::semantic::render::swift) struct Marks {
    pub fragments: Vec<Fragment>,
}
impl Marks {
    pub fn add(
        &mut self,
        origin: OriginId,
        start: u64,
        end: u64,
        role: MappingRole,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        if start == end {
            return Ok(());
        }
        k.admit_items(1)?;
        self.fragments.try_reserve(1).map_err(|_| E::Limit)?;
        self.fragments.push(Fragment {
            origin,
            start,
            end,
            role,
        });
        Ok(())
    }
    pub fn declaration(
        &mut self,
        origin: OriginId,
        start: u64,
        out: &Text,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        self.add(origin, start, out.position(), MappingRole::Declaration, k)
    }
    pub fn glue(
        &mut self,
        origin: OriginId,
        start: u64,
        out: &Text,
        k: &mut Kernel<'_, '_>,
    ) -> Result<(), E> {
        self.add(origin, start, out.position(), MappingRole::GeneratedGlue, k)
    }
}
