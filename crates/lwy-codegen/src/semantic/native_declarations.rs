//! Closed native declarations; structural host trust never issues Source authority.
mod ids;
mod catalogue;
mod type_catalogue;
mod model;
mod wire;
pub(in crate::semantic) mod admission;
mod selection;
pub use admission::CNativeDeclarationsV1;
pub use admission::read_c_native_declarations_v1;
pub use catalogue::FunctionId;
pub use ids::*;
pub use model::*;
pub use selection::*;
