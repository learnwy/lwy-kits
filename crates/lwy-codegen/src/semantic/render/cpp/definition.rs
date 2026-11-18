//! Ordinary operation and type definitions: operation definitions and their
//! typed inputs, the ordinary definition table, the Types factory export, the
//! type table carrier, and the compiled-code helper carrier with its spec.
//! Grouped to keep the `cpp` folder within the source-file cap; members stay
//! private to the `cpp` renderer exactly as they were before the move.
pub(in crate::semantic::render::cpp) mod compiled_code;
pub(in crate::semantic::render::cpp) mod operation_definition;
pub(in crate::semantic::render::cpp) mod ordinary_inputs;
pub(in crate::semantic::render::cpp) mod ordinary_table;
pub(in crate::semantic::render::cpp) mod type_factory;
pub(in crate::semantic::render::cpp) mod type_table;
