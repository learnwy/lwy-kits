//! Total symbol/declaration closure and local generic binder checks.
mod identities;
use super::super::{kernel::Kernel, wire::codec::wire_write, *};
use crate::semantic::{graph::*, request::*, target_types::*};
use TargetResourceReadErrorV1 as E;

/// One immutable admitted declaration table with complete canonical keys.
pub(in crate::semantic::target_resource) struct CanonicalIndex<'a>(
    super::super::model::ordered_keys::OrderedKeys<'a, DeclarationBindingV1>,
);
impl<'a> CanonicalIndex<'a> {
    fn new(declarations: &'a [DeclarationBindingV1], k: &mut Kernel<'_, '_>) -> Result<Self, E> {
        Ok(Self(k.canonical_keys(declarations, |declaration| {
            &declaration.symbol
        })?))
    }
    pub(in crate::semantic::target_resource) fn view(&self) -> CanonicalDeclarations<'_> {
        CanonicalDeclarations(&self.0)
    }
}
/// Borrowed order proof; keys cannot outlive their immutable admitted table.
#[derive(Clone, Copy)]
pub(in crate::semantic::target_resource) struct CanonicalDeclarations<'a>(
    &'a super::super::model::ordered_keys::OrderedKeys<'a, DeclarationBindingV1>,
);
impl<'a> CanonicalDeclarations<'a> {
    pub(in crate::semantic::target_resource) fn find(
        self,
        symbol: &RenderSymbolId,
        k: &mut Kernel<'_, '_>,
    ) -> Result<&'a DeclarationBindingV1, E> {
        let expected = k.key(symbol)?;
        self.0.find(&expected, k)?.ok_or(E::MissingReference)
    }
}
#[derive(Clone, Copy)]
pub(in crate::semantic::target_resource) enum DeclarationLookup<'a> {
    Unordered(&'a [DeclarationBindingV1]),
    Canonical(CanonicalDeclarations<'a>),
}
impl<'a> DeclarationLookup<'a> {
    pub(in crate::semantic::target_resource) fn find(
        self,
        symbol: &RenderSymbolId,
        k: &mut Kernel<'_, '_>,
    ) -> Result<&'a DeclarationBindingV1, E> {
        match self {
            Self::Unordered(entries) => find(entries, symbol, k),
            Self::Canonical(entries) => entries.find(symbol, k),
        }
    }
}
pub(in crate::semantic::target_resource) fn find<'a>(
    declarations: &'a [DeclarationBindingV1],
    symbol: &RenderSymbolId,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a DeclarationBindingV1, E> {
    for declaration in declarations {
        k.unit()?;
        if k.equal(&declaration.symbol, symbol)? {
            return Ok(declaration);
        }
    }
    Err(E::MissingReference)
}
pub(in crate::semantic::target_resource) fn helper_signature_canonical(
    signature: &DeclSignature,
    declarations: CanonicalDeclarations<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    super::declaration_expressions::helper_signature_canonical(signature, declarations, k)
}
pub(in crate::semantic::target_resource) fn validate(
    resource: &TargetTypeResourceV1,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let canonical = CanonicalIndex::new(&resource.declarations, k)?;
    let declarations = canonical.view();
    for contract in &resource.request.helper_contracts {
        for symbol in &contract.symbols {
            helper_signature_canonical(&symbol.signature, declarations, k).map_err(|error| {
                if error == E::Limit {
                    error
                } else {
                    E::HelperMismatch
                }
            })?;
        }
    }
    for import in &resource.helper_imports {
        helper_signature_canonical(&import.declaration, declarations, k).map_err(|error| {
            if error == E::Limit {
                error
            } else {
                E::HelperMismatch
            }
        })?;
    }
    for binding in &resource.range_bindings {
        for (symbol, expected) in [
            (&binding.to_wire, &binding.to_wire_signature),
            (&binding.from_wire, &binding.from_wire_signature),
        ] {
            let declaration = declarations.find(symbol, k).map_err(|error| {
                if error == E::Limit {
                    error
                } else {
                    E::RangeMismatch
                }
            })?;
            let DeclarationBodyV1::Callable { signature } = &declaration.body else {
                return Err(E::RangeMismatch);
            };
            if !k.equal(signature, expected)? {
                return Err(E::RangeMismatch);
            }
        }
    }
    validate_native_exports(
        &resource.request,
        DeclarationLookup::Canonical(declarations),
        k,
    )?;
    bodies(declarations, k)?;
    validate_values_canonical(resource, declarations, k)
}
pub(in crate::semantic::target_resource) fn validate_values_canonical<
    T: super::super::wire::Wire,
>(
    value: &T,
    declarations: CanonicalDeclarations<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    identities::validate_values_with(value, DeclarationLookup::Canonical(declarations), k)
}
pub(in crate::semantic::target_resource) fn validate_bodies<'a>(
    declarations: &'a [DeclarationBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<CanonicalIndex<'a>, E> {
    let canonical = CanonicalIndex::new(declarations, k)?;
    bodies(canonical.view(), k)?;
    Ok(canonical)
}
fn bodies(declarations: CanonicalDeclarations<'_>, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    for declaration in declarations.0.values() {
        k.unit()?;
        match &declaration.body {
            DeclarationBodyV1::Type {
                type_parameters,
                const_parameters,
                codec_profile_parameters,
            } => {
                if matches!(
                    declaration.symbol.kind,
                    DeclarationKind::Function | DeclarationKind::Method
                ) {
                    return Err(E::GraphInvalid);
                }
                super::declaration_expressions::bounds(
                    type_parameters,
                    const_parameters,
                    codec_profile_parameters,
                    declaration.symbol.kind == DeclarationKind::Trait,
                    declarations,
                    k,
                )?;
            }
            DeclarationBodyV1::Callable { signature } => {
                if !matches!(
                    declaration.symbol.kind,
                    DeclarationKind::Function | DeclarationKind::Method | DeclarationKind::Case
                ) {
                    return Err(E::GraphInvalid);
                }
                super::declaration_expressions::declaration_signature(
                    signature,
                    declarations,
                    declaration.symbol.kind == DeclarationKind::Method,
                    k,
                )?;
            }
            DeclarationBodyV1::IdentityOnly => {}
        }
    }
    Ok(())
}

pub(in crate::semantic::target_resource) fn native_exports(
    request: &TypeEmissionRequest,
    declarations: &[DeclarationBindingV1],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    validate_native_exports(request, DeclarationLookup::Unordered(declarations), k)
}
fn validate_native_exports(
    request: &TypeEmissionRequest,
    declarations: DeclarationLookup<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for export in &request.native_exports {
        if !matches!(
            declarations.find(&export.function, k)?.body,
            DeclarationBodyV1::Callable { .. }
        ) {
            return Err(E::GraphInvalid);
        }
    }
    Ok(())
}

#[cfg(test)]
mod task78_canonical_lookup_tests {
    use super::super::super::preparation::preparation_test_support as fixture;
    use super::*;
    use crate::semantic::render_control::*;
    use std::cell::Cell;
    struct Probe(Cell<RenderControlStateV1>);
    impl RenderControlProbeV1 for Probe {
        fn poll(&self) -> RenderControlStateV1 {
            self.0.get()
        }
    }
    fn rows() -> Vec<DeclarationBindingV1> {
        let original = fixture::symbol("same", DeclarationKind::Function);
        let mut other_package = original.clone();
        other_package.module.package.source = fixture::digest(b"other instance");
        let mut other_path = original.clone();
        other_path.declaration_path.push("inner".into());
        [other_path, original, other_package]
            .into_iter()
            .enumerate()
            .map(|(i, symbol)| DeclarationBindingV1 {
                symbol,
                origin: OriginId(i as u64 + 1),
                body: DeclarationBodyV1::IdentityOnly,
            })
            .collect()
    }
    #[test]
    fn task78_canonical_lookup_preserves_full_identity_and_missing_reference() {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue));
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
            1_000_000,
        )
        .unwrap();
        let mut k = Kernel {
            work: &mut work,
            bytes: 1_000_000,
        };
        let mut rows = rows();
        k.sort(&mut rows, |row| &row.symbol).unwrap();
        k.canonical(&rows, |row| &row.symbol).unwrap();
        let canonical = CanonicalIndex::new(&rows, &mut k).unwrap();
        let table = canonical.view();
        for row in &rows {
            assert!(std::ptr::eq(table.find(&row.symbol, &mut k).unwrap(), row));
        }
        let mut missing = rows[0].symbol.clone();
        missing.kind = DeclarationKind::Constant;
        assert!(matches!(
            table.find(&missing, &mut k),
            Err(E::MissingReference)
        ));
    }
    #[test]
    fn task78_canonical_lookup_requires_original_order_admission() {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue));
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
            1_000_000,
        )
        .unwrap();
        let mut k = Kernel {
            work: &mut work,
            bytes: 1_000_000,
        };
        let mut rows = rows();
        k.sort(&mut rows, |row| &row.symbol).unwrap();
        rows.reverse();
        assert!(matches!(validate_bodies(&rows, &mut k), Err(E::Encoding)));
    }
    #[test]
    fn task78_canonical_lookup_retains_limit_and_first_control() {
        let probe = Probe(Cell::new(RenderControlStateV1::Continue));
        let mut rows = rows();
        {
            let mut work = RenderWorkV1::new(
                SourceRenderControlV1 {
                    probe: &probe,
                    max_work_between_polls: 1,
                },
                1_000_000,
            )
            .unwrap();
            let mut k = Kernel {
                work: &mut work,
                bytes: 1_000_000,
            };
            k.sort(&mut rows, |row| &row.symbol).unwrap();
            k.canonical(&rows, |row| &row.symbol).unwrap();
            let canonical = CanonicalIndex::new(&rows, &mut k).unwrap();
            k.tighten_steps(k.performed() + 1).unwrap();
            assert!(matches!(
                canonical.view().find(&rows[0].symbol, &mut k),
                Err(E::Limit)
            ));
        }
        let mut work = RenderWorkV1::new(
            SourceRenderControlV1 {
                probe: &probe,
                max_work_between_polls: 1,
            },
            1_000_000,
        )
        .unwrap();
        let canonical = CanonicalIndex::new(
            &rows,
            &mut Kernel {
                work: &mut work,
                bytes: 1_000_000,
            },
        )
        .unwrap();
        probe.0.set(RenderControlStateV1::Cancelled);
        assert!(matches!(
            canonical.view().find(
                &rows[0].symbol,
                &mut Kernel {
                    work: &mut work,
                    bytes: 1_000_000
                }
            ),
            Err(E::Limit)
        ));
        probe.0.set(RenderControlStateV1::Invalidated);
        assert!(matches!(
            work.poll(),
            Err(SourceTypeRenderErrorV1::Cancelled)
        ));
    }
}
