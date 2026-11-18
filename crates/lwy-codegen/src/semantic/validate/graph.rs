//! Graph-local validation cluster: concrete identities, shape laws and topology.
mod graph;
mod topology;

pub(in crate::semantic::validate) use graph::validate;
