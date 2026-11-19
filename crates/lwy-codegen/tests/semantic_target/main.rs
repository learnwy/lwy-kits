//! Target-resource projection, control, range, review, and work-owner integration tests.
//!
//! `support` holds the shared structural target-resource fixtures, and `hasher` groups the
//! internal-hasher authority witnesses. The pipeline suites are sibling submodules grouped by
//! responsibility so every folder stays readable at a glance.
mod support;

mod control;
mod hasher;
mod range;
mod resource;
mod review;
mod work;
