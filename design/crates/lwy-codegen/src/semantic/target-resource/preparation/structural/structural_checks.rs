//! Ordinary arguments use the existing controlled validation owners, without a resource DTO.
use super::super::super::{wire::closed_wire::Kernel, *};
use crate::semantic::{request::*, target_types::*, validate::*};
use TargetResourceReadErrorV1 as E;
use std::collections::BTreeSet;

fn error(code: RenderRejectCode, issue: ValidationIssue) -> RenderRejected {
    let mut result = super::super::super::assembly::admission::source::mapped_at(
        E::RequestMismatch,
        "structural.rule",
    );
    result.code = code;
    result.issue = issue;
    result.diagnostics[0].message = format!(
        "Request-bound target resource rejected (stage=structural.rule, reason={:?}/{:?})",
        result.code, result.issue,
    );
    result
}
fn graph_error(value: E) -> RenderRejected {
    let mut result =
        super::super::super::assembly::admission::source::mapped_at(value, "structural");
    if value == E::HelperMismatch {
        result.code = RenderRejectCode::GraphInvalid;
        result.issue = ValidationIssue::Helper;
    }
    result
}
fn codec_error(value: E) -> RenderRejected {
    match value {
        E::Limit | E::MissingReference => graph_error(value),
        _ => {
            let mut result = super::super::super::assembly::admission::source::mapped_at(
                value,
                "structural.codec",
            );
            result.code = RenderRejectCode::UnsupportedCodec;
            result.issue = ValidationIssue::Codec;
            result
        }
    }
}
fn requirement(
    required: &HelperRequirement,
    request: &TypeEmissionRequest,
    k: &mut Kernel<'_, '_>,
) -> Result<(), RenderRejected> {
    if required.symbols.is_empty() {
        return Err(error(
            RenderRejectCode::GraphInvalid,
            ValidationIssue::Helper,
        ));
    }
    k.order(&required.symbols, |symbol| symbol)
        .map_err(graph_error)?;
    let contract = k
        .find(&request.helper_contracts, &required.contract_id, |c| &c.id)
        .map_err(graph_error)?
        .ok_or_else(|| error(RenderRejectCode::MissingHelper, ValidationIssue::Helper))?;
    if !k
        .equal(&contract.revision, &required.revision)
        .map_err(graph_error)?
    {
        return Err(error(
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Helper,
        ));
    }
    super::super::super::codec::helpers::requirement(required, &request.helper_contracts, k)
        .map_err(|e| {
            if e == E::HelperMismatch {
                error(RenderRejectCode::MissingHelper, ValidationIssue::Helper)
            } else {
                graph_error(e)
            }
        })
}
fn binding(
    value: &TargetHelperBindingV1,
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), RenderRejected> {
    requirement(&value.requirement, request, k)?;
    let contract = k
        .find(
            &request.helper_contracts,
            &value.requirement.contract_id,
            |c| &c.id,
        )
        .map_err(graph_error)?
        .ok_or_else(|| error(RenderRejectCode::MissingHelper, ValidationIssue::Helper))?;
    let symbol = k
        .find(&contract.symbols, &value.symbol_id, |s| &s.id)
        .map_err(graph_error)?
        .ok_or_else(|| error(RenderRejectCode::MissingHelper, ValidationIssue::Helper))?;
    let abi = match (&value.abi, &symbol.abi) {
        (BoundaryAbi::LanguageModule { .. }, None) => true,
        (BoundaryAbi::Native { contract }, Some(actual)) => {
            k.equal(contract, actual).map_err(graph_error)?
        }
        _ => false,
    };
    if !abi
        || !k
            .equal(&contract.public_entry, &value.target.package.public_entry)
            .map_err(graph_error)?
        || !k
            .equal(&symbol.signature, &value.declaration)
            .map_err(graph_error)?
        || !k
            .contains(&value.requirement.symbols, &value.symbol_id)
            .map_err(graph_error)?
        || (!k
            .equal(&value.target.package, &options.package.package)
            .map_err(graph_error)?
            && !k
                .contains(&options.package.dependencies, &value.target.package)
                .map_err(graph_error)?)
    {
        return Err(error(
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Helper,
        ));
    }
    k.ident(&value.target.name).map_err(graph_error)?;
    if value.target.module.is_empty() {
        return Err(error(
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Helper,
        ));
    }
    for token in &value.target.module {
        k.ident(token).map_err(graph_error)?;
    }
    Ok(())
}
pub(in crate::semantic::target_resource) fn validate(
    request: &TypeEmissionRequest,
    options: &TargetRenderOptionsV1,
    validation: &RenderValidationContext,
    range: Option<&RangeRenderInputsV1<'_>>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), RenderRejected> {
    super::super::super::graph::provenance::provenance::range_request_bounds(request, k)
        .map_err(graph_error)?;
    super::super::super::graph::provenance::provenance::request(request, k).map_err(graph_error)?;
    if !k
        .equal(&request.graph.semantics, &validation.semantics)
        .map_err(graph_error)?
    {
        return Err(error(
            RenderRejectCode::ContractMismatch,
            ValidationIssue::Identity,
        ));
    }
    let mut origins = BTreeSet::new();
    for origin in &request.origins.entries {
        k.unit().map_err(graph_error)?;
        origins.insert(origin.id);
    }
    super::super::super::graph::validate(&request.graph.nodes, &origins, k).map_err(graph_error)?;
    super::super::super::graph::definitions::identities(
        &request.graph.nodes,
        super::super::super::graph::definitions::IdentityDomain::OriginalGraph,
        k,
    )
    .map_err(graph_error)?;
    super::super::super::graph::provenance::provenance::values(options, k).map_err(graph_error)?;
    super::super::preparation_checks::layouts(request, &options.layouts, None, k)
        .map_err(graph_error)?;
    super::super::preparation_checks::graph_opaque(request, options, validation, k)
        .map_err(graph_error)?;
    k.order(&options.opaque, |o| &o.declaration)
        .map_err(graph_error)?;
    for contract in &request.helper_contracts {
        k.unit().map_err(graph_error)?;
        for symbol in &contract.symbols {
            k.unit().map_err(graph_error)?;
            super::super::super::graph::declaration_expressions::structural_signature(
                &symbol.signature,
                k,
            )
            .map_err(graph_error)?;
        }
        for needed in &contract.transitive {
            requirement(needed, request, k)?;
        }
    }
    let bindings = range.map_or(&[][..], |r| r.bindings);
    super::super::super::graph::ranges::bindings(request, bindings, k).map_err(graph_error)?;
    super::super::super::codec::helpers::range_requirements(request, bindings, k)
        .map_err(graph_error)?;
    for value in &options.bindings {
        binding(value, request, options, k)?;
    }
    for opaque in &options.opaque {
        k.unit().map_err(graph_error)?;
        for value in &opaque.operations {
            binding(value, request, options, k)?;
        }
    }
    k.order(&request.codecs, |c| &c.identity).map_err(|e| {
        if e == E::Limit {
            graph_error(e)
        } else {
            error(RenderRejectCode::ContractMismatch, ValidationIssue::Codec)
        }
    })?;
    for codec in &request.codecs {
        k.unit().map_err(graph_error)?;
        if codec.identity.edition != "L1"
            || codec.identity.schema_version == 0
            || codec.identity.package.is_empty()
            || codec.identity.module.is_empty()
            || codec.identity.root_type.is_empty()
        {
            return Err(error(
                RenderRejectCode::ContractMismatch,
                ValidationIssue::Codec,
            ));
        }
    }
    super::super::super::codec::codecs::eligibility(request, bindings, k).map_err(codec_error)?;
    for index in 0..request.codecs.len() {
        k.unit().map_err(graph_error)?;
        super::super::super::codec::codecs::plan(request, bindings, index, k)
            .map_err(codec_error)?;
    }
    Ok(())
}
