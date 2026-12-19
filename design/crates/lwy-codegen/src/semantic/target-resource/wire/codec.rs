//! Wire codec subcarrier: schema-driven maps and shapes, the token parser,
//! iterative typed reader and writer, resource and schema Wire implementations,
//! and the bounded task stack shared by reader and writer.

pub(in crate::semantic::target_resource) mod wire_map;
pub(in crate::semantic::target_resource) mod wire_parse;
pub(in crate::semantic::target_resource) mod wire_read;
pub(in crate::semantic::target_resource) mod wire_resource;
pub(in crate::semantic::target_resource) mod wire_schema;
pub(in crate::semantic::target_resource) mod wire_shapes;
pub(in crate::semantic::target_resource) mod wire_stack;
pub(in crate::semantic::target_resource) mod wire_write;
