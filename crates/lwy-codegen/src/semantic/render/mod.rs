//! Concrete target renderers. Structural validation alone never emits source.
pub mod c;
#[cfg(feature = "semantic-typescript")]
pub mod typescript;
#[cfg(feature = "semantic-swift")]
pub mod swift;
#[cfg(feature = "semantic-rust")]
pub mod rust;
#[cfg(feature = "semantic-kotlin")]
pub mod kotlin;
#[cfg(feature = "semantic-cpp")]
pub mod cpp;
