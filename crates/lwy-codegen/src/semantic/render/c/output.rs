//! Shared output/work ledger. Charge before copying, including hashing input.
use super::context::failure;
use crate::semantic::{request::RenderLimits, validate::*};
use std::fmt::{self, Write};
pub(super) struct Ledger<'a> {
    pub bytes: u64,
    pub steps: u64,
    pub cancelled: &'a dyn Fn() -> bool,
}
impl<'a> Ledger<'a> {
    pub fn new(limits: &RenderLimits, cancelled: &'a dyn Fn() -> bool) -> Self {
        Self {
            bytes: limits.artifact_bytes,
            steps: limits.steps,
            cancelled,
        }
    }
    pub fn charge(&mut self, count: usize) -> Result<(), RenderRejected> {
        if (self.cancelled)() {
            return Err(failure(RenderRejectCode::Limit, ValidationIssue::Steps));
        }
        self.steps = self
            .steps
            .checked_sub(count as u64)
            .ok_or_else(|| failure(RenderRejectCode::Limit, ValidationIssue::Steps))?;
        Ok(())
    }
    pub fn push(&mut self, out: &mut String, text: &str) -> Result<(), RenderRejected> {
        self.charge(text.len())?;
        self.bytes = self
            .bytes
            .checked_sub(text.len() as u64)
            .ok_or_else(|| failure(RenderRejectCode::Limit, ValidationIssue::Limits))?;
        out.push_str(text);
        Ok(())
    }
    pub fn formatted(
        &mut self,
        out: &mut String,
        args: fmt::Arguments<'_>,
    ) -> Result<(), RenderRejected> {
        let mut writer = Output {
            ledger: self,
            out,
            error: None,
        };
        if writer.write_fmt(args).is_err() {
            return Err(writer
                .error
                .unwrap_or_else(|| failure(RenderRejectCode::Limit, ValidationIssue::Limits)));
        }
        Ok(())
    }
}
struct Output<'a, 'b> {
    ledger: &'a mut Ledger<'b>,
    out: &'a mut String,
    error: Option<RenderRejected>,
}
impl Write for Output<'_, '_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.ledger.push(self.out, s).map_err(|e| {
            self.error = Some(e);
            fmt::Error
        })
    }
}
