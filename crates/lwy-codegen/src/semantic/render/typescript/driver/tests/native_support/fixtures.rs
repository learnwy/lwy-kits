//! Synthetic native-adapter fixture builders for the Boolean and ordinary-sum witnesses.
use super::*;
mod fixture;
mod project_fixture;
pub(super) use fixture::run;
pub(super) use project_fixture::{with_project, with_tag};
