//! Concrete target renderers. Structural validation alone never emits source.
pub mod c;
#[cfg(feature = "semantic-typescript")]
pub mod typescript;
#[cfg(feature = "semantic-swift")]
pub mod swift;
