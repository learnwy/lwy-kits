//! Range specialization retains authenticated factories and exact integer domains.
use crate::semantic::{
    graph::*,
    range_protocol::RangeProtocolBindingV1,
    render_control::SourceTypeRenderErrorV1,
    target_resource::SourceTargetWorkV1,
    validate::{RenderRejectCode, RenderRejected, ValidationIssue},
};
/// Closed eight-kind domain. Counts/magnitudes remain unsigned64 even for Int8.
pub(in crate::semantic::render::typescript) struct IntegerDomain {
    pub kind: ScalarKind,
    pub bits: u8,
    pub lower: i128,
    pub upper: i128,
}
pub(in crate::semantic::render::typescript) fn domain(kind: ScalarKind) -> Option<IntegerDomain> {
    use ScalarKind::*;
    let (bits, lower, upper) = match kind {
        Int8 => (8, i128::from(i8::MIN), i128::from(i8::MAX)),
        Int16 => (16, i128::from(i16::MIN), i128::from(i16::MAX)),
        Int32 => (32, i128::from(i32::MIN), i128::from(i32::MAX)),
        Int64 => (64, i128::from(i64::MIN), i128::from(i64::MAX)),
        UInt8 => (8, 0, i128::from(u8::MAX)),
        UInt16 => (16, 0, i128::from(u16::MAX)),
        UInt32 => (32, 0, i128::from(u32::MAX)),
        UInt64 => (64, 0, i128::from(u64::MAX)),
        _ => return None,
    };
    Some(IntegerDomain {
        kind,
        bits,
        lower,
        upper,
    })
}
/// This IR never reconstructs an owner identity or a private factory from spelling.
pub(in crate::semantic::render::typescript) struct RangeIr<'a> {
    pub range: TypeId,
    pub domain: IntegerDomain,
    pub binding: &'a RangeProtocolBindingV1,
}
fn mismatch() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::ContractMismatch,
        issue: ValidationIssue::Conversion,
        diagnostics: vec![],
    }
}
fn limit() -> RenderRejected {
    RenderRejected {
        code: RenderRejectCode::Limit,
        issue: ValidationIssue::Limits,
        diagnostics: vec![],
    }
}
pub(in crate::semantic::render::typescript) fn ranges<'a>(
    owner: &mut SourceTargetWorkV1<'a, '_>,
) -> Result<Vec<RangeIr<'a>>, SourceTypeRenderErrorV1> {
    let Some(inputs) = owner.range_inputs()? else {
        return Ok(Vec::new());
    };
    owner.admit_items(inputs.bindings.len() as u64)?;
    let mut output = Vec::new();
    if output.try_reserve_exact(inputs.bindings.len()).is_err() {
        return owner.reject(limit());
    }
    for binding in inputs.bindings {
        owner.unit()?;
        let mut integer = None;
        let mut range = None;
        for node in &inputs.request.graph.nodes {
            owner.unit()?;
            if node.id == binding.integer {
                integer = Some(node);
            }
            if node.id == binding.range {
                range = Some(node);
            }
        }
        let (Some(integer), Some(range)) = (integer, range) else {
            return owner.reject(mismatch());
        };
        let TypeShape::Range(child) = range.shape else {
            return owner.reject(mismatch());
        };
        if child != binding.integer {
            return owner.reject(mismatch());
        }
        let TypeShape::Scalar(kind) = integer.shape else {
            return owner.reject(mismatch());
        };
        let Some(domain) = domain(kind) else {
            return owner.reject(mismatch());
        };
        output.push(RangeIr {
            range: binding.range,
            domain,
            binding,
        });
    }
    owner.poll()?;
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wide_unsigned_and_signed_bounds_never_narrow_to_host_number() {
        let unsigned = domain(ScalarKind::UInt64).unwrap();
        assert_eq!(unsigned.lower, 0);
        assert_eq!(unsigned.upper, 18_446_744_073_709_551_615);
        assert_eq!(unsigned.bits, 64);
        let signed = domain(ScalarKind::Int64).unwrap();
        assert_eq!(signed.lower, -9_223_372_036_854_775_808);
        assert_eq!(signed.upper, 9_223_372_036_854_775_807);
        assert!(domain(ScalarKind::BigInt).is_none());
        assert!(domain(ScalarKind::Float64).is_none());
    }
}
