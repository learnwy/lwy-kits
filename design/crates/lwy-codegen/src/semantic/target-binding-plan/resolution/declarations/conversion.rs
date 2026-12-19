//! Finite standard conversion rows retain a separate checked generic declaration.
use super::*;
use crate::semantic::graph::{
    DeclarationKind, Ownership, PackageInstanceId, RenderSymbolId, ReturnOwnership, ScalarKind,
};

pub(in crate::semantic::target_binding_plan) fn mode(
    symbol: &RenderSymbolId,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<&'static str>, E> {
    if symbol.kind != DeclarationKind::Function
        || symbol.occurrence.is_some()
        || symbol.module.path != ["std", "numbers", "numeric"]
    {
        return Ok(None);
    }
    let name = match symbol.declaration_path.as_slice() {
        [name] if name == "exact" => "exact",
        [name] if name == "rounded" => "rounded",
        _ => return Ok(None),
    };
    Ok(
        (super::super::super::syntax::same(&inputs.library.name, "lwy.std.l1", k)?
            && k.equal(&symbol.module.package, inputs.library)?)
        .then_some(name),
    )
}

pub(in crate::semantic::target_binding_plan) struct ConversionDeclaration<'a> {
    pub(in crate::semantic::target_binding_plan) finite: &'a DeclSignature,
    pub(in crate::semantic::target_binding_plan) header: &'a DeclSignature,
    pub(in crate::semantic::target_binding_plan) declaration_origin:
        crate::semantic::graph::OriginId,
}
pub(in crate::semantic::target_binding_plan) fn validate(
    mode: &str,
    instance: &BindingInstanceV1,
    row: &LeafDispositionV1,
    declaration: ConversionDeclaration<'_>,
    input: &BindingDeclarationInputV1<'_>,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let ConversionDeclaration {
        finite,
        header,
        declaration_origin,
    } = declaration;
    let BuiltinSourceRef::Symbol(symbol) = &row.source else {
        return Err(E::IdentityMismatch);
    };
    if !k.equal(symbol, input.declaration)? || declaration_origin != row.origin {
        return Err(E::IdentityMismatch);
    }
    let origin = inputs
        .view
        .origins
        .find(row.origin, k)?
        .ok_or(R::MissingReference)?;
    let source = origin.source.as_ref().ok_or(R::MissingReference)?;
    let anchor = origin.symbol.as_ref().ok_or(R::MissingReference)?;
    if origin.transform != OriginTransform::Source
        || !k.equal(anchor, symbol)?
        || !k.equal(&source.file.package, inputs.library)?
        || !super::super::super::syntax::same(&source.file.path, "std/numbers/numeric.lwy", k)?
    {
        return Err(E::IdentityMismatch);
    }

    let [DeclArgument::Type(input_ty), DeclArgument::Type(output_ty)] =
        instance.key.arguments.as_slice()
    else {
        return Err(E::SignatureMismatch);
    };
    if input.formal_order != [BindingArgumentKindV1::Type, BindingArgumentKindV1::Type]
        || input.type_arguments != [0, 1]
        || !input.length_arguments.is_empty()
        || !input.profile_arguments.is_empty()
        || input.self_type.is_some()
        || input.intrinsic_effects.is_some()
    {
        return Err(E::SignatureMismatch);
    }
    let source_name = carrier(input_ty, inputs, k)?;
    let destination_name = carrier(output_ty, inputs, k)?;
    k.admit_items(row.leaf.len() as u64)?;
    if !row
        .leaf
        .split('/')
        .eq(["N", source_name, destination_name, mode])
        || mode == "rounded" && !matches!(source_name, "Decimal" | "Float32" | "Float64")
    {
        return Err(E::IdentityMismatch);
    }
    validate_header(mode, header, inputs, k)?;
    require_concrete(finite, &instance.key, k)?;

    let [requirement] = row.requirements.as_slice() else {
        return Err(R::HelperMismatch.into());
    };
    if requirement.contract_id != "H-NUM"
        || !matches!(requirement.symbols.as_slice(), [leaf] if leaf == &row.leaf)
        || !k.equal(&instance.selection.requirement, requirement)?
        || !k.equal(&instance.selection.symbol_id, &row.leaf)?
    {
        return Err(R::HelperMismatch.into());
    }
    Ok(())
}

fn validate_header(
    mode: &str,
    header: &DeclSignature,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let [x, y] = header.type_parameters.as_slice() else {
        return Err(E::SignatureMismatch);
    };
    if !header.const_parameters.is_empty()
        || !header.codec_profile_parameters.is_empty()
        || header.call_mode != DeclCallMode::Sync
        || header.return_ownership != ReturnOwnership::Value
        || !header.effects.is_empty()
    {
        return Err(E::SignatureMismatch);
    }
    for (formal, name) in [(x, "X"), (y, "Y")] {
        let [bound] = formal.bounds.as_slice() else {
            return Err(E::SignatureMismatch);
        };
        if formal.name != name
            || !bound.arguments.is_empty()
            || !standard(
                &bound.trait_symbol,
                inputs.library,
                ["std", "core", "constraints"],
                "Numeric",
                DeclarationKind::Trait,
                k,
            )?
        {
            return Err(E::SignatureMismatch);
        }
    }
    let first = match (mode, header.parameters.as_slice()) {
        ("exact", [value]) => value,
        ("rounded", [value, rounding]) if rounding.ownership == Ownership::Value => {
            let Some(symbol) = unparameterized(&rounding.ty) else {
                return Err(E::SignatureMismatch);
            };
            if !standard(
                symbol,
                inputs.library,
                ["std", "numbers", "rounding"],
                "Rounding",
                DeclarationKind::Enum,
                k,
            )? {
                return Err(E::SignatureMismatch);
            }
            value
        }
        _ => return Err(E::SignatureMismatch),
    };
    let DeclType::Named { symbol, args } = &header.returns else {
        return Err(E::SignatureMismatch);
    };
    let [
        DeclArgument::Type(DeclType::Parameter(1)),
        DeclArgument::Type(error),
    ] = args.as_slice()
    else {
        return Err(E::SignatureMismatch);
    };
    let Some(error) = unparameterized(error) else {
        return Err(E::SignatureMismatch);
    };
    if first.ownership != Ownership::Value
        || first.ty != DeclType::Parameter(0)
        || !k.equal(symbol, inputs.result)?
        || !standard(
            symbol,
            inputs.library,
            ["std", "core", "result"],
            "Result",
            DeclarationKind::Union,
            k,
        )?
        || !standard(
            error,
            inputs.library,
            ["std", "numbers", "conversion_error"],
            "ConversionError",
            DeclarationKind::Enum,
            k,
        )?
    {
        return Err(E::SignatureMismatch);
    }
    Ok(())
}

pub(in crate::semantic::target_binding_plan) fn require_concrete(
    signature: &DeclSignature,
    key: &ConcreteBindingKeyV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let normalized = super::super::super::key::normalized_signature(signature, k)?;
    if !k.equal(normalized.get(), &key.signature)? {
        return Err(E::SignatureMismatch);
    }
    Ok(())
}

fn standard(
    symbol: &RenderSymbolId,
    library: &PackageInstanceId,
    module: [&str; 3],
    name: &str,
    kind: DeclarationKind,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(symbol.kind == kind
        && symbol.occurrence.is_none()
        && symbol.module.path == module
        && symbol.declaration_path == [name]
        && k.equal(&symbol.module.package, library)?)
}

fn unparameterized(ty: &DeclType) -> Option<&RenderSymbolId> {
    match ty {
        DeclType::Named { symbol, args } if args.is_empty() => Some(symbol),
        _ => None,
    }
}

fn carrier(
    ty: &DeclType,
    inputs: &SemanticInputs<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<&'static str, E> {
    let symbol = unparameterized(ty).ok_or(E::SignatureMismatch)?;
    if symbol.kind != DeclarationKind::BuiltinType
        || symbol.occurrence.is_some()
        || !k.equal(&symbol.module.package, inputs.library)?
    {
        return Err(E::SignatureMismatch);
    }
    let mut found = None;
    for scalar in inputs.scalars {
        k.unit()?;
        if k.equal(scalar.declaration, symbol)? && found.replace(scalar.kind).is_some() {
            return Err(R::DuplicateKey.into());
        }
    }
    use ScalarKind::*;
    let kind = found.ok_or(E::SignatureMismatch)?;
    let name = match kind {
        Int8 => "Int8",
        Int16 => "Int16",
        Int32 => "Int32",
        Int64 => "Int64",
        UInt8 => "UInt8",
        UInt16 => "UInt16",
        UInt32 => "UInt32",
        UInt64 => "UInt64",
        BigInt => "BigInt",
        Decimal => "Decimal",
        Float32 => "Float32",
        Float64 => "Float64",
        _ => return Err(E::SignatureMismatch),
    };
    if symbol.declaration_path != [name] {
        return Err(E::SignatureMismatch);
    }
    Ok(name)
}
