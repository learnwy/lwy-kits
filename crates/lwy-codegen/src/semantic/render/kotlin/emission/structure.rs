//! The structural-storage cluster: ordinary collection, array, and sum source
//! declarations, factory array witnesses, concrete callable storage, and the
//! shared source-generation module they build on. Grouped to keep the
//! `emission` folder within the source-file cap; members stay scoped to the
//! emission module exactly as before.

mod array_make;
pub(super) mod callable;
pub(super) mod composite;
mod factory_array;
mod list_make;
pub(super) mod source;
mod sum;
mod sum_construct;
