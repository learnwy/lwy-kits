//! Semantic-internal access to the single closed Wire implementation.
pub(in crate::semantic) use super::super::kernel::Kernel;
pub(in crate::semantic) use super::{
    codec::{wire_read::Reader, wire_stack::Stack, wire_write::Writer},
    wire::{Cleanup, Wire, wire_enum, wire_record, wire_units},
};
