//! Semantic-internal access to the single closed Wire implementation.
pub(in crate::semantic) use super::{
    kernel::Kernel,
    wire::{Cleanup, Wire, wire_enum, wire_record, wire_units},
    wire_parse::parse,
    wire_read::Reader,
    wire_stack::Stack,
    wire_write::Writer,
};
