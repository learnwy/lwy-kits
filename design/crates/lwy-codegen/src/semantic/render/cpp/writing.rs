//! The C++ source-writing pass: graph emission and operation bodies, schema
//! writing, declaration spans, scalar views, counted text output, and the bool
//! example emission. The CMake/config/profile templates stay beside the
//! carriers that include them. Grouped to keep the `cpp` folder within the
//! source-file cap; members stay private to the `cpp` renderer exactly as
//! they were before the move.
pub(in crate::semantic::render::cpp) mod declaration_spans;
pub(in crate::semantic::render::cpp) mod emission;
pub(in crate::semantic::render::cpp) mod graph_bodies;
pub(in crate::semantic::render::cpp) mod graph_emission;
pub(in crate::semantic::render::cpp) mod graph_schema;
pub(in crate::semantic::render::cpp) mod scalar_views;
pub(in crate::semantic::render::cpp) mod text;
