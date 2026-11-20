//! Exact graph-based support for the approved std FMT/debug declaration.
use super::shape;
use crate::semantic::{
    graph::*,
    request::*,
    target_binding_plan::{BindingBuiltinCategoryV1, BindingBuiltinInputV1, BuiltinSourceRef},
    target_resource::{
        RangeRenderInputsV1, TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel,
    },
    target_types::{ProfileId, TargetPackagePlanV1, TargetSymbol, TargetSymbolKindV1},
};

/// Caller-approved FMT/debug declaration and its concrete original graph references.
///
/// The caller supplies the builtin from the admitted standard bundle, as for other
/// `BindingBuiltinInputV1` inputs. The renderer checks it against the attached Range
/// owner, the exact request semantics and the complete ordered support shapes.
pub struct KotlinRangeDebugSupportV1<'a> {
    /// Original catalogue leaf and declaration, selected by the checked producer.
    pub builtin: BindingBuiltinInputV1<'a>,
    /// Independent APP and profile composition approval for the selected source helper.
    pub approval: &'a KotlinRangeDebugPortApprovalV1<'a>,
    /// Actual graph node for the approved std DebugLimits record.
    pub limits: TypeId,
    /// Actual graph node for Result<String, SizeError>.
    pub result: TypeId,
}

/// Trusted caller composition for the source helper and its selected APP port.
///
/// Obtain this from the profile and package owner, independently of the request
/// and its captured builtin. This bridges the source catalogue contract to an
/// ordinary Kotlin language-module entry without changing either public entry.
pub struct KotlinRangeDebugPortApprovalV1<'a> {
    /// Exact selected target profile and revision.
    pub profile: &'a ProfileId,
    /// Exact approved source declaration from the admitted std package.
    pub source: &'a RenderSymbolId,
    /// Exact approved source helper requirement, including revision and symbol.
    pub requirement: &'a HelperRequirement,
    /// Exact APP package digest and Kotlin language-module port.
    pub target: &'a TargetSymbol,
}

#[derive(Clone, Copy)]
pub(super) struct Plan {
    pub limits: TypeId,
    pub result: TypeId,
    pub size_error: TypeId,
    pub max_depth: TypeId,
    pub max_bytes: TypeId,
}

impl Plan {
    pub(super) fn module_suffix(self, id: TypeId) -> Option<&'static str> {
        if id == self.limits {
            Some("debug_limits")
        } else if id == self.size_error {
            Some("overflow")
        } else {
            None
        }
    }
}
pub(super) fn admit(
    range: &RangeRenderInputsV1<'_>,
    support: &KotlinRangeDebugSupportV1<'_>,
    package_plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<Plan, E> {
    let request = range.request;
    let builtin = &support.builtin;
    let BuiltinSourceRef::Symbol(source) = builtin.source else {
        return Err(E::ProjectionMismatch);
    };
    approve_port(source, builtin, support.approval, package_plan, k)?;
    let package = &source.module.package;
    if !literal(&package.name, "lwy.std.l1", k)?
        || !symbol(
            source,
            package,
            &["std", "text", "format"],
            "debug",
            DeclarationKind::Function,
            k,
        )?
        || !literal(builtin.leaf, "FMT/debug", k)?
        || builtin.category != BindingBuiltinCategoryV1::Intrinsic
        || builtin.static_only
        || !k.equal(builtin.semantics, &request.graph.semantics)?
    {
        return Err(E::ProjectionMismatch);
    }
    let mut selected = false;
    for binding in range.bindings {
        let node = shape::find(&request.graph.nodes, binding.range, k)?;
        for derive in &node.derives {
            if literal(&derive.protocol, "Debug", k)? {
                if !symbol(
                    &binding.identity.declaration,
                    package,
                    &["std", "numbers", "range"],
                    "Range",
                    DeclarationKind::BuiltinType,
                    k,
                )? {
                    return Err(E::RangeMismatch);
                }
                selected = true;
            }
        }
    }
    if !selected {
        return Err(E::RangeMismatch);
    }
    let signature = builtin.signature.ok_or(E::MissingReference)?;
    let [parameter, limits_arg] = signature.parameters.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    let [type_parameter] = signature.type_parameters.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    let [bound] = type_parameter.bounds.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    if !matches!(parameter.ty, DeclType::Parameter(0))
        || parameter.ownership != Ownership::Value
        || limits_arg.ownership != Ownership::Value
        || signature.return_ownership != ReturnOwnership::Value
        || signature.call_mode != DeclCallMode::Sync
        || !signature.effects.is_empty()
        || !signature.const_parameters.is_empty()
        || !signature.codec_profile_parameters.is_empty()
        || !bound.arguments.is_empty()
        || !symbol(
            &bound.trait_symbol,
            package,
            &["std", "core", "constraints"],
            "Debug",
            DeclarationKind::Trait,
            k,
        )?
    {
        return Err(E::ProjectionMismatch);
    }
    let limits_decl = unparameterized(&limits_arg.ty)?;
    let DeclType::Named {
        symbol: result_decl,
        args,
    } = &signature.returns
    else {
        return Err(E::ProjectionMismatch);
    };
    let [DeclArgument::Type(text), DeclArgument::Type(error)] = args.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    let error_decl = unparameterized(error)?;
    if !symbol(
        limits_decl,
        package,
        &["std", "core", "debug_limits"],
        "DebugLimits",
        DeclarationKind::Record,
        k,
    )? || !symbol(
        result_decl,
        package,
        &["std", "core", "result"],
        "Result",
        DeclarationKind::Union,
        k,
    )? || !symbol(
        unparameterized(text)?,
        package,
        &["std", "text", "string"],
        "String",
        DeclarationKind::BuiltinType,
        k,
    )? || !symbol(
        error_decl,
        package,
        &["std", "core", "overflow"],
        "SizeError",
        DeclarationKind::Enum,
        k,
    )? {
        return Err(E::ProjectionMismatch);
    }

    let limits = shape::find(&request.graph.nodes, support.limits, k)?;
    let TypeShape::Record { identity, fields } = &limits.shape else {
        return Err(E::ProjectionMismatch);
    };
    let [depth, bytes] = fields.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    if !identity_matches(identity, limits_decl, k)?
        || !field(request, depth, "max_depth", ScalarKind::UInt32, k)?
        || !field(request, bytes, "max_bytes", ScalarKind::UInt64, k)?
    {
        return Err(E::ProjectionMismatch);
    }
    let result = shape::find(&request.graph.nodes, support.result, k)?;
    let TypeShape::Result { ok, error } = result.shape else {
        return Err(E::ProjectionMismatch);
    };
    if shape::find(&request.graph.nodes, ok, k)?.shape != TypeShape::Scalar(ScalarKind::String) {
        return Err(E::ProjectionMismatch);
    }
    let error = shape::find(&request.graph.nodes, error, k)?;
    let TypeShape::Enum { identity, cases } = &error.shape else {
        return Err(E::ProjectionMismatch);
    };
    let [case] = cases.as_slice() else {
        return Err(E::ProjectionMismatch);
    };
    if !identity_matches(identity, error_decl, k)?
        || !literal(&case.name, "limit", k)?
        || !literal(&case.wire_name, "limit", k)?
        || case.constructor_visibility != Visibility::Public
        || [limits, result, error]
            .iter()
            .any(|node| !node.derives.is_empty())
    {
        return Err(E::ProjectionMismatch);
    }
    Ok(Plan {
        limits: limits.id,
        result: result.id,
        size_error: error.id,
        max_depth: depth.ty,
        max_bytes: bytes.ty,
    })
}

fn approve_port(
    source: &RenderSymbolId,
    builtin: &BindingBuiltinInputV1<'_>,
    approval: &KotlinRangeDebugPortApprovalV1<'_>,
    plan: &TargetPackagePlanV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let [requirement] = builtin.requirements else {
        return Err(E::HelperMismatch);
    };
    let [symbol] = requirement.symbols.as_slice() else {
        return Err(E::HelperMismatch);
    };
    let [core] = plan.dependencies.as_slice() else {
        return Err(E::HelperMismatch);
    };
    let [domain, app, namespace, owner] = approval.target.module.as_slice() else {
        return Err(E::HelperMismatch);
    };
    if !literal(symbol, builtin.leaf, k)?
        || requirement.contract_id.is_empty()
        || requirement.revision.major == 0
        || !k.equal(requirement, approval.requirement)?
        || !k.equal(source, approval.source)?
        || !k.equal(&plan.profile, approval.profile)?
        || !k.equal(&approval.target.package, core)?
        || approval.target.kind != TargetSymbolKindV1::Function
        || !literal(domain, "learnwy", k)?
        || !literal(app, "app", k)?
        || !literal(namespace, "std", k)?
        || !literal(owner, "RangeDebug", k)?
        || !literal(&approval.target.name, "formatOwned", k)?
    {
        return Err(E::HelperMismatch);
    }
    Ok(())
}

fn field(
    request: &TypeEmissionRequest,
    field: &RenderedField,
    name: &str,
    kind: ScalarKind,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(!field.optional
        && field.visibility == Visibility::Public
        && literal(&field.name, name, k)?
        && literal(&field.wire_name, name, k)?
        && shape::find(&request.graph.nodes, field.ty, k)?.shape == TypeShape::Scalar(kind))
}

fn unparameterized(ty: &DeclType) -> Result<&RenderSymbolId, E> {
    match ty {
        DeclType::Named { symbol, args } if args.is_empty() => Ok(symbol),
        _ => Err(E::ProjectionMismatch),
    }
}

fn identity_matches(
    identity: &ConcreteTypeIdentity,
    declaration: &RenderSymbolId,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(identity.type_arguments.is_empty()
        && identity.const_arguments.is_empty()
        && k.equal(&identity.declaration, declaration)?)
}

fn literal(actual: &str, expected: &str, k: &mut Kernel<'_, '_>) -> Result<bool, E> {
    Ok(k.compare_bytes(actual.as_bytes(), expected.as_bytes())?
        .is_eq())
}

fn symbol(
    symbol: &RenderSymbolId,
    package: &PackageInstanceId,
    module: &[&str],
    name: &str,
    kind: DeclarationKind,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if symbol.kind != kind
        || symbol.occurrence.is_some()
        || !k.equal(&symbol.module.package, package)?
        || symbol.module.path.len() != module.len()
    {
        return Ok(false);
    }
    let [actual_name] = symbol.declaration_path.as_slice() else {
        return Ok(false);
    };
    for (actual, expected) in symbol.module.path.iter().zip(module) {
        if !literal(actual, expected, k)? {
            return Ok(false);
        }
    }
    literal(actual_name, name, k)
}
