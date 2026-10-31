//! Work accounting and first-observation latching for shared kernels.
use super::{
    RenderControlStateV1, SourceRenderControlV1, SourceTypeRenderErrorV1, control::failure,
};
use crate::semantic::validate::{RenderRejectCode, RenderRejected, ValidationIssue};

/// One call's metering owner. It never invokes the probe during destruction.
pub struct RenderWorkV1<'a> {
    control: SourceRenderControlV1<'a>,
    terminal: Option<RenderControlStateV1>,
    since_poll: u32,
    remaining: u64,
    performed: u64,
    #[cfg(test)]
    test_units: Option<&'a std::cell::Cell<u64>>,
}

impl<'a> RenderWorkV1<'a> {
    /// Validate the interval, then poll before any useful work.
    pub fn new(
        control: SourceRenderControlV1<'a>,
        steps: u64,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        Self::with_terminal(control, steps, None)
    }
    pub(crate) fn with_terminal(
        control: SourceRenderControlV1<'a>,
        steps: u64,
        terminal: Option<RenderControlStateV1>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        if !(1..=256).contains(&control.max_work_between_polls) {
            return Err(SourceTypeRenderErrorV1::Rejected(failure(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Limits,
            )));
        }
        let mut owner = Self {
            control,
            terminal: terminal.filter(|state| *state != RenderControlStateV1::Continue),
            since_poll: 0,
            remaining: steps,
            performed: 0,
            #[cfg(test)]
            test_units: None,
        };
        owner.poll()?;
        Ok(owner)
    }

    /// Poll at a stage transition or immediately before publication.
    pub fn poll(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
        if self.terminal.is_none() {
            let observed = self.control.probe.poll();
            if observed != RenderControlStateV1::Continue {
                self.terminal = Some(observed);
            }
            self.since_poll = 0;
        }
        match self.terminal {
            Some(RenderControlStateV1::Cancelled) => Err(SourceTypeRenderErrorV1::Cancelled),
            Some(RenderControlStateV1::Invalidated) => Err(SourceTypeRenderErrorV1::Invalidated),
            _ => Ok(()),
        }
    }

    /// Admit exactly one elementary unit before performing it.
    ///
    /// A unit is one scalar/byte comparison, bounded UTF scalar decode, visit or
    /// byte copy/hash/output. Callers must split variable-length operations; a
    /// collection clone, sort, hash or identifier scan is never one unit.
    pub fn unit(&mut self) -> Result<(), SourceTypeRenderErrorV1> {
        if self.terminal.is_some() || self.since_poll == self.control.max_work_between_polls {
            self.poll()?;
        }
        let Some(remaining) = self.remaining.checked_sub(1) else {
            return self.reject(failure(RenderRejectCode::Limit, ValidationIssue::Steps));
        };
        self.remaining = remaining;
        self.performed += 1;
        self.since_poll += 1;
        #[cfg(test)]
        if let Some(units) = self.test_units {
            units.set(units.get() + 1);
        }
        Ok(())
    }

    /// A pending structural rejection polls before returning its unchanged value.
    pub fn reject<T>(&mut self, error: RenderRejected) -> Result<T, SourceTypeRenderErrorV1> {
        self.poll()?;
        Err(SourceTypeRenderErrorV1::Rejected(error))
    }

    /// Number of elementary units admitted by this owner.
    pub fn performed(&self) -> u64 {
        self.performed
    }
    pub(crate) fn retained_terminal(&self) -> Option<RenderControlStateV1> {
        self.terminal
    }
    #[cfg(test)]
    pub(crate) fn count_units(&mut self, units: &'a std::cell::Cell<u64>) {
        self.test_units = Some(units);
    }
    pub(crate) fn observe(
        &mut self,
        state: RenderControlStateV1,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        if self.terminal.is_none() && state != RenderControlStateV1::Continue {
            self.terminal = Some(state);
        }
        self.poll()
    }
    /// Tighten the total call budget after admitting a nested request's limits.
    pub fn tighten_steps(&mut self, steps: u64) -> Result<(), SourceTypeRenderErrorV1> {
        let Some(remaining) = steps.checked_sub(self.performed) else {
            return self.reject(failure(RenderRejectCode::Limit, ValidationIssue::Steps));
        };
        self.remaining = self.remaining.min(remaining);
        Ok(())
    }
    /// Check a lower bound on future item visits before reserving their storage.
    /// This does not debit or reset work; each actual visit still calls `unit`.
    pub fn admit_items(&mut self, items: u64) -> Result<(), SourceTypeRenderErrorV1> {
        if items > self.remaining {
            return self.reject(failure(RenderRejectCode::Limit, ValidationIssue::Steps));
        }
        Ok(())
    }
    pub(crate) fn inherit_spent(&mut self, steps: u64) -> Result<(), SourceTypeRenderErrorV1> {
        let Some(remaining) = self.remaining.checked_sub(steps) else {
            return self.reject(failure(RenderRejectCode::Limit, ValidationIssue::Steps));
        };
        let Some(performed) = self.performed.checked_add(steps) else {
            return self.reject(failure(RenderRejectCode::Limit, ValidationIssue::Steps));
        };
        self.remaining = remaining;
        self.performed = performed;
        Ok(())
    }

    /// Compare bytes with a poll-bounded comparison for long metadata keys.
    pub fn compare_bytes(
        &mut self,
        left: &[u8],
        right: &[u8],
    ) -> Result<std::cmp::Ordering, SourceTypeRenderErrorV1> {
        for (a, b) in left.iter().zip(right) {
            self.unit()?;
            let order = a.cmp(b);
            if !order.is_eq() {
                return Ok(order);
            }
        }
        self.unit()?;
        Ok(left.len().cmp(&right.len()))
    }
}
