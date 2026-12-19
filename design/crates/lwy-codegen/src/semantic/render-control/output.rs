//! A provisional byte owner publishes only after a final control poll.
use super::{RenderWorkV1, SourceTypeRenderErrorV1, control::failure};
use crate::semantic::{
    graph::Digest,
    validate::{RenderRejectCode, ValidationIssue},
};
use sha2::{Digest as _, Sha256};

/// Call-local output. Dropping it discards all provisional bytes without polling.
pub struct RenderBufferV1 {
    bytes: Vec<u8>,
    planned_bytes: usize,
    failed: Option<SourceTypeRenderErrorV1>,
}

impl RenderBufferV1 {
    /// Reserve the exact planned size before useful output, without copying old bytes.
    ///
    /// A preceding controlled sizing pass supplies `planned_bytes`. The byte
    /// quota is only a limit; it is never used as an allocation request.
    pub fn new(
        planned_bytes: u64,
        byte_limit: u64,
        work: &mut RenderWorkV1<'_>,
    ) -> Result<Self, SourceTypeRenderErrorV1> {
        work.poll()?;
        if planned_bytes > byte_limit {
            work.note_resource_bound("artifact_bytes", planned_bytes, byte_limit);
            return work.reject(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
        }
        work.admit_items(planned_bytes)?;
        let Ok(capacity) = usize::try_from(planned_bytes) else {
            return work.reject(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
        };
        let mut bytes = Vec::new();
        if bytes.try_reserve_exact(capacity).is_err() {
            return work.reject(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
        }
        work.poll()?;
        Ok(Self {
            bytes,
            planned_bytes: capacity,
            failed: None,
        })
    }

    /// Copy bytes only after capacity/limit admission and per-byte work admission.
    pub fn append(
        &mut self,
        input: &[u8],
        byte_limit: u64,
        work: &mut RenderWorkV1<'_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        if let Some(error) = &self.failed {
            return Err(error.clone());
        }
        let result = self.append_inner(input, byte_limit, work);
        if let Err(error) = &result {
            self.failed = Some(error.clone());
        }
        result
    }

    fn append_inner(
        &mut self,
        input: &[u8],
        byte_limit: u64,
        work: &mut RenderWorkV1<'_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        let Some(length) = self.bytes.len().checked_add(input.len()) else {
            return work.reject(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
        };
        if u64::try_from(length).is_err() || length as u64 > byte_limit {
            if let Ok(required) = u64::try_from(length) {
                work.note_resource_bound("artifact_bytes", required, byte_limit);
            }
            return work.reject(failure(RenderRejectCode::Limit, ValidationIssue::Limits));
        }
        if self.planned_bytes < length {
            return work.reject(failure(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Limits,
            ));
        }
        for byte in input {
            work.unit()?;
            self.bytes.push(*byte);
        }
        Ok(())
    }

    /// Finish privately computed bytes at a successful final poll.
    pub fn finish(self, work: &mut RenderWorkV1<'_>) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        if let Some(error) = self.failed {
            return Err(error);
        }
        if self.bytes.len() != self.planned_bytes {
            return work.reject(failure(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Limits,
            ));
        }
        work.poll()?;
        Ok(self.bytes)
    }
}

/// Hash bytes with per-byte admission; no opaque variable-length hash call.
pub fn render_digest_v1(
    bytes: &[u8],
    work: &mut RenderWorkV1<'_>,
) -> Result<Digest, SourceTypeRenderErrorV1> {
    work.poll()?;
    let mut hash = Sha256::new();
    for byte in bytes {
        work.unit()?;
        hash.update([*byte]);
    }
    work.poll()?;
    work.admit_items(64)?;
    let digest = hash.finalize();
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut value = String::with_capacity(64);
    for byte in digest {
        work.unit()?;
        value.push(char::from(HEX[usize::from(byte >> 4)]));
        work.unit()?;
        value.push(char::from(HEX[usize::from(byte & 15)]));
    }
    work.poll()?;
    Ok(Digest(value))
}
