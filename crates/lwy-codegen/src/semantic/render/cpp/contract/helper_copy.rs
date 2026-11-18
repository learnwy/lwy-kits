//! Fallible pre-request copies of original helper declarations on the caller's allowance.
use crate::semantic::{graph::*, render_control::SourceTypeRenderErrorV1 as E, request::*};
type Charge<'a> = dyn FnMut(u64) -> Result<(), E> + 'a;
fn allocation() -> E {
    super::helper_metadata::allocation()
}
fn text(value: &str, charge: &mut Charge<'_>) -> Result<String, E> {
    charge(value.len() as u64)?;
    let mut out = String::new();
    out.try_reserve_exact(value.len())
        .map_err(|_| allocation())?;
    out.push_str(value);
    Ok(out)
}
fn list<T, U>(
    values: &[T],
    charge: &mut Charge<'_>,
    mut copy: impl FnMut(&T, &mut Charge<'_>) -> Result<U, E>,
) -> Result<Vec<U>, E> {
    charge(values.len() as u64)?;
    let mut out = Vec::new();
    out.try_reserve_exact(values.len())
        .map_err(|_| allocation())?;
    for value in values {
        charge(1)?;
        out.push(copy(value, charge)?);
    }
    Ok(out)
}
fn revision(value: &Revision, c: &mut Charge<'_>) -> Result<Revision, E> {
    Ok(Revision {
        component: text(&value.component, c)?,
        major: value.major,
        minor: value.minor,
        patch: value.patch,
        content: Digest(text(&value.content.0, c)?),
    })
}
fn symbol(value: &RenderSymbolId, c: &mut Charge<'_>) -> Result<RenderSymbolId, E> {
    let p = &value.module.package;
    let v = &p.version;
    Ok(RenderSymbolId {
        module: ModuleId {
            package: PackageInstanceId {
                name: text(&p.name, c)?,
                source: Digest(text(&p.source.0, c)?),
                version: SemVersion {
                    major: v.major,
                    minor: v.minor,
                    patch: v.patch,
                    prerelease: v.prerelease.as_ref().map(|s| text(s, c)).transpose()?,
                    build: v.build.as_ref().map(|s| text(s, c)).transpose()?,
                },
            },
            path: list(&value.module.path, c, |s, c| text(s, c))?,
        },
        declaration_path: list(&value.declaration_path, c, |s, c| text(s, c))?,
        kind: value.kind,
        occurrence: value.occurrence,
    })
}
fn ty(value: &DeclType, c: &mut Charge<'_>) -> Result<DeclType, E> {
    c(1)?;
    match value {
        DeclType::Parameter(n) => Ok(DeclType::Parameter(*n)),
        DeclType::SelfType => Ok(DeclType::SelfType),
        DeclType::Named { symbol: s, args } => Ok(DeclType::Named {
            symbol: symbol(s, c)?,
            args: list(args, c, |a, c| {
                Ok(match a {
                    DeclArgument::Type(t) => DeclArgument::Type(ty(t, c)?),
                    DeclArgument::Length(n) => DeclArgument::Length(*n),
                    DeclArgument::LengthParameter(n) => DeclArgument::LengthParameter(*n),
                    DeclArgument::CodecProfile(p) => DeclArgument::CodecProfile(*p),
                    DeclArgument::CodecProfileParameter(n) => {
                        DeclArgument::CodecProfileParameter(*n)
                    }
                })
            })?,
        }),
        DeclType::Tuple(items) => Ok(DeclType::Tuple(list(items, c, ty)?)),
        DeclType::Callable(call) => {
            c(1)?;
            Ok(DeclType::Callable(Box::new(signature(call, c)?)))
        }
    }
}
fn signature(value: &DeclSignature, c: &mut Charge<'_>) -> Result<DeclSignature, E> {
    Ok(DeclSignature {
        type_parameters: list(&value.type_parameters, c, |p, c| {
            Ok(TypeParameterDecl {
                name: text(&p.name, c)?,
                bounds: list(&p.bounds, c, |b, c| {
                    Ok(BoundDecl {
                        trait_symbol: symbol(&b.trait_symbol, c)?,
                        arguments: list(&b.arguments, c, ty)?,
                    })
                })?,
            })
        })?,
        const_parameters: list(&value.const_parameters, c, |p, c| {
            Ok(ConstParameterDecl {
                name: text(&p.name, c)?,
            })
        })?,
        codec_profile_parameters: list(&value.codec_profile_parameters, c, |s, c| text(s, c))?,
        parameters: list(&value.parameters, c, |p, c| {
            Ok(ParameterDecl {
                name: text(&p.name, c)?,
                ty: ty(&p.ty, c)?,
                ownership: p.ownership,
            })
        })?,
        returns: ty(&value.returns, c)?,
        return_ownership: value.return_ownership,
        call_mode: value.call_mode,
        effects: list(&value.effects, c, |e, c| {
            Ok(OperationRef {
                interface_id: text(&e.interface_id, c)?,
                version: e.version,
                operation: text(&e.operation, c)?,
            })
        })?,
    })
}
fn abi(value: &RenderAbiContract, c: &mut Charge<'_>) -> Result<RenderAbiContract, E> {
    Ok(RenderAbiContract {
        id: text(&value.id, c)?,
        major: value.major,
        minor: value.minor,
        calling_convention: value.calling_convention,
        target_triple: text(&value.target_triple, c)?,
        pointer_bits: value.pointer_bits,
        byte_bits: value.byte_bits,
        endianness: value.endianness,
        layout: value.layout,
        allocator_id: value
            .allocator_id
            .as_ref()
            .map(|s| text(s, c))
            .transpose()?,
        panic_exception_mode: value.panic_exception_mode,
        thread_contract: revision(&value.thread_contract, c)?,
    })
}
/// Copy original declaration metadata only; package/implementation selection and
/// Source checking remain with their existing owners.
pub fn copy_cpp_helper_contracts_with_charge_v1(
    values: &[HelperContract],
    charge: &mut impl FnMut(u64) -> Result<(), E>,
) -> Result<Vec<HelperContract>, E> {
    list(values, charge, |h, c| {
        Ok(HelperContract {
            id: text(&h.id, c)?,
            revision: revision(&h.revision, c)?,
            public_entry: text(&h.public_entry, c)?,
            symbols: list(&h.symbols, c, |s, c| {
                Ok(HelperSymbol {
                    id: text(&s.id, c)?,
                    signature: signature(&s.signature, c)?,
                    abi: s.abi.as_ref().map(|a| abi(a, c)).transpose()?,
                })
            })?,
            algorithm_revision: revision(&h.algorithm_revision, c)?,
            data_revisions: list(&h.data_revisions, c, revision)?,
            catalogue_leaves: list(&h.catalogue_leaves, c, |s, c| text(s, c))?,
            transitive: list(&h.transitive, c, |r, c| {
                Ok(HelperRequirement {
                    contract_id: text(&r.contract_id, c)?,
                    revision: revision(&r.revision, c)?,
                    symbols: list(&r.symbols, c, |s, c| text(s, c))?,
                })
            })?,
        })
    })
}
