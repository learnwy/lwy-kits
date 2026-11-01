//! Executable public routes compose the original accepted work owner.
mod generated;
mod policy;
mod executable;
mod ordinary;
mod bound;
mod source;
use executable as run;
pub use generated::*;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod original_fixture;
#[cfg(test)]
mod original_tests;
