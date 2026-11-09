mod source;
mod assemble;
mod index;
mod debug;
mod family;
mod range;
mod range_factory;
mod nested_range;
mod protocols;
mod ir;
mod nominal;
mod admission;
mod composite;
mod sum;
mod sum_construct;
mod list_make;
mod array_make;
mod factory_array;
mod callable;
use admission::admit;

use super::emission_ir::{CallableDeclaration, Declaration, OwnerDeclaration};
use super::{debug_support, driver, package, shape, text};
use crate::semantic::{
    graph::*,
    request::*,
    symbol::*,
    target_resource::{RangeRenderInputsV1, TargetResourceReadErrorV1 as E, closed_wire::Kernel},
    target_types::*,
    validate::*,
};

pub(super) struct Emission {
    pub package: NativePackageRef,
    pub types: TargetTypesV1,
    pub declarations: Vec<Declaration>,
    pub owners: Vec<OwnerDeclaration>,
    pub callables: Vec<CallableDeclaration>,
}

pub(super) struct EmissionOptions<'a, 'f> {
    pub(super) debug: Option<debug_support::Plan>,
    pub(super) requirements: &'a [HelperRequirement],
    pub(super) record_ir: bool,
    pub(super) factory: Option<&'a package::KotlinFactoryTypesInputV1<'f>>,
}
pub(super) fn emit(
    r: &TypeEmissionRequest,
    plan: &TargetPackagePlanV1,
    attachment: Option<&RangeRenderInputsV1<'_>>,
    input: EmissionOptions<'_, '_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Emission, RenderRejected> {
    let EmissionOptions { debug, factory, .. } = input;
    let bindings = attachment.map_or(&[][..], |attached| attached.bindings);
    let mut scalars = range::Scalars::default();
    let mut private_count = 0usize;
    for node in &r.graph.nodes {
        k.unit().map_err(driver::wire_error)?;
        match node.shape {
            TypeShape::Scalar(ScalarKind::Unit) => scalars.unit = Some(node.id),
            TypeShape::Scalar(ScalarKind::Bool) => scalars.boolean = Some(node.id),
            TypeShape::Scalar(ScalarKind::UInt64) => scalars.index = Some(node.id),
            TypeShape::Scalar(ScalarKind::Int64) => scalars.step = Some(node.id),
            _ => {}
        }
    }
    for node in &r.graph.nodes {
        k.unit().map_err(driver::wire_error)?;
        if factory.is_some()
            && (nominal::supports(&node.shape)
                || composite::supports(&node.shape)
                || callable::supports(node))
        {
            if scalars.unit.is_none() {
                return Err(driver::reject(
                    ValidationIssue::Kind,
                    RenderRejectCode::ContractMismatch,
                    "Include the original Unit support type for stored value retirement",
                    Some(node.origin),
                ));
            }
        } else if range::private_wire(r, bindings, node, k).map_err(driver::wire_error)? {
            private_count += 1;
        } else if matches!(node.shape, TypeShape::Range(_)) {
            let binding = range::binding(bindings, node.id, k).map_err(driver::wire_error)?;
            range::admit(node, binding, scalars, debug, k)?;
        } else if !debug.is_some_and(|support| {
            [support.limits, support.size_error, support.result].contains(&node.id)
        }) {
            admit(r, node, scalars.unit, bindings, k)?;
        }
    }
    assemble::assemble(r, plan, bindings, private_count, scalars, input, k)
        .map_err(driver::wire_error)
}
