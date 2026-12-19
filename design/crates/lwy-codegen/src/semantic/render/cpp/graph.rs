//! The C++ type graph: schema model, operation synthesis, optional protocol
//! laws, sum constructors, and the closed physical ports over them. Grouped to
//! keep the `cpp` folder within the source-file cap; members stay private to
//! the `cpp` renderer exactly as they were before the move.
pub(in crate::semantic::render::cpp) mod graph_model;
pub(in crate::semantic::render::cpp) mod graph_operations;
pub(in crate::semantic::render::cpp) mod graph_protocols;
pub(in crate::semantic::render::cpp) mod graph_sums;
pub(in crate::semantic::render::cpp) mod ports;
