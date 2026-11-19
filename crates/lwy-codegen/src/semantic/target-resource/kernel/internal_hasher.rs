//! Early independent non-value selection and shared use-site confinement.
mod inputs;
mod admission;
mod uses;
pub(in crate::semantic) use admission::{admit, bodies, imports};
pub use inputs::*;
pub(in crate::semantic) use uses::{
    api, non_value, reference, reject_reference, reject_symbols, signature,
};

#[cfg(test)]
pub(in crate::semantic) mod scan_observer;
