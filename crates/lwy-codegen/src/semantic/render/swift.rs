//! Swift 6 semantic emission through selected public LwyAppCore contracts.
mod rejection;
mod scalar;
mod text;
mod package;
mod admission;
mod names;
mod emission;
mod completion;
mod driver;
mod representation;
mod nominal;
mod registered_factory;
mod support;
mod array;
mod value;
mod member_api;
mod source_marks;
mod codec;
pub use driver::*;

#[cfg(test)]
mod tests;
