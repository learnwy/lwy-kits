//! The C++ emission pipeline: driver entry points, the private emission IR and
//! its composition, physical storage declarations, final writer-file
//! composition, and the pre-emission operation planning. Grouped to keep the
//! `cpp` folder within the source-file cap; members stay private to the `cpp`
//! renderer exactly as they were before the move.
pub(in crate::semantic::render::cpp) mod composition;
pub(in crate::semantic::render::cpp) mod driver;
pub(in crate::semantic::render::cpp) mod emission_ir;
pub(in crate::semantic::render::cpp) mod planning;
pub(in crate::semantic::render::cpp) mod storage;
