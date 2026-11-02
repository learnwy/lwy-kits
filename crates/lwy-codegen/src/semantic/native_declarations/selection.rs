//! Request-local selection; a portable catalogue is not a reusable source capability.
use super::{admission::*, catalogue::FunctionId, ids::*, model::*};
use crate::semantic::target_resource::SourceTargetWorkV1;
use CNativeDeclarationErrorV1 as E;
pub(super) fn requirements(
    r: &CNativeSelectionRequirementsV1,
    e: &CNativeExpectedV1,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    w.poll().map_err(mapped)?;
    for (a, b) in [
        (&r.input_identity, &e.requirements.input_identity),
        (&r.key_inventory, &e.requirements.key_inventory),
    ] {
        validate_digest(&a.0, w)?;
        validate_digest(&b.0, w)?;
        same(
            w,
            a.0.as_bytes(),
            b.0.as_bytes(),
            E::SourceAssociationMismatch,
        )?;
    }
    let request = w.request();
    for other in [&e.requirements.semantic_helpers, &request.helper_contracts] {
        let equal = w
            .with_wire(
                request,
                |k| k.equal(&r.semantic_helpers, other),
                wire_rejection,
            )
            .map_err(mapped)?;
        if !equal {
            return Err(E::SemanticSignatureMismatch);
        }
    }
    for pair in r.semantic_helpers.windows(2) {
        if !w
            .compare_bytes(pair[0].id.as_bytes(), pair[1].id.as_bytes())
            .map_err(mapped)?
            .is_lt()
        {
            return Err(E::Duplicate);
        }
    }
    ordered(&r.source_selectors, CSourceHelperApi::spelling, w)?;
    ordered(&r.support, CSourceSupportApiV1::spelling, w)?;
    ordered(&r.data_types, NativeTypeId::spelling, w)?;
    ordered(&r.callbacks, CallbackId::spelling, w)?;
    for id in &r.source_selectors {
        unit(w)?;
        if !matches!(
            id,
            CSourceHelperApi::SourceCallV4
                | CSourceHelperApi::SourceCompositionV1
                | CSourceHelperApi::ValueCompositionV1
        ) {
            return Err(E::UnsupportedSelection);
        }
    }
    if r.source_selectors
        != [
            CSourceHelperApi::SourceCallV4,
            CSourceHelperApi::SourceCompositionV1,
            CSourceHelperApi::ValueCompositionV1,
        ]
    {
        return Err(E::UnsupportedSelection);
    }
    if r.support != CSourceSupportApiV1::ALL {
        return Err(E::UnsupportedSelection);
    }
    for (actual, expected) in [(
        &r.source_selectors[..],
        &e.requirements.source_selectors[..],
    )] {
        if actual.len() != expected.len() {
            return Err(E::SelectionMismatch);
        }
        for (a, b) in actual.iter().zip(expected) {
            unit(w)?;
            if a != b {
                return Err(E::SelectionMismatch);
            }
        }
    }
    if r.uses.len() != e.requirements.uses.len()
        || r.data_types.len() != e.requirements.data_types.len()
        || r.callbacks.len() != e.requirements.callbacks.len()
        || r.support.len() != e.requirements.support.len()
    {
        return Err(E::SelectionMismatch);
    }
    for (a, b) in r.support.iter().zip(&e.requirements.support) {
        unit(w)?;
        if a != b {
            return Err(E::SelectionMismatch);
        }
    }
    for (a, b) in r.data_types.iter().zip(&e.requirements.data_types) {
        unit(w)?;
        if a != b {
            return Err(E::SelectionMismatch);
        }
    }
    for (a, b) in r.callbacks.iter().zip(&e.requirements.callbacks) {
        unit(w)?;
        if a != b {
            return Err(E::SelectionMismatch);
        }
    }
    let mut prev: Option<&CNativeUseV1> = None;
    for (a, b) in r.uses.iter().zip(&e.requirements.uses) {
        unit(w)?;
        if let Some(p) = prev {
            let order = p
                .site
                .cmp(&a.site)
                .then_with(|| p.function.spelling().cmp(a.function.spelling()));
            // Function names are fixed bounded catalogue strings; still debit their bytes.
            same(
                w,
                p.function.spelling().as_bytes(),
                p.function.spelling().as_bytes(),
                E::SelectionMismatch,
            )?;
            if !order.is_lt() {
                return Err(E::Duplicate);
            }
        }
        if let CNativeUseSiteV1::SourceOperation { code, operation } = &a.site {
            if code.category != CSourceKeyCategoryV1::Code
                || operation.category != CSourceKeyCategoryV1::Operation
                || code.id == 0
                || operation.id == 0
            {
                return Err(E::SourceAssociationMismatch);
            }
        }
        if a != b {
            return Err(E::SelectionMismatch);
        }
        prev = Some(a);
    }
    w.poll().map_err(mapped)
}
fn ordered<T: Copy>(
    items: &[T],
    spell: impl Fn(T) -> &'static str,
    w: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), E> {
    for pair in items.windows(2) {
        if !w
            .compare_bytes(spell(pair[0]).as_bytes(), spell(pair[1]).as_bytes())
            .map_err(mapped)?
            .is_lt()
        {
            return Err(E::Duplicate);
        }
    }
    Ok(())
}
/// Selected declarations retain the exact admitted owner and original live projection.
pub struct CSourceNativeSelectionV1<'d, 'a> {
    pub(super) declarations: &'d CNativeDeclarationsV1<'a>,
}
impl<'a> CNativeDeclarationsV1<'a> {
    /// Select only the complete independently expected use set, under the same attempt.
    pub fn select<'d>(
        &'d self,
        r: &CNativeSelectionRequirementsV1,
        e: &CNativeExpectedV1,
        w: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<CSourceNativeSelectionV1<'d, 'a>, E> {
        w.check_identity(&self.identity).map_err(mapped)?;
        if !std::ptr::eq(e, self.expected) {
            return Err(E::SourceAssociationMismatch);
        }
        requirements(r, e, w)?;
        w.poll().map_err(mapped)?;
        Ok(CSourceNativeSelectionV1 { declarations: self })
    }
}
impl CSourceNativeSelectionV1<'_, '_> {
    /// Recheck the source projection and attempt at each composed read/publication.
    pub fn check(
        &self,
        r: &CNativeSelectionRequirementsV1,
        w: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), E> {
        w.check_identity(&self.declarations.identity)
            .map_err(mapped)?;
        requirements(r, self.declarations.expected, w)
    }
    /// Exact immutable original host expectation; no native/source authority is issued.
    pub fn expected(&self) -> &CNativeExpectedV1 {
        self.declarations.expected
    }
    /// Resolve an actually selected function, never an arbitrary C name.
    pub fn function(
        &self,
        id: FunctionId,
        r: &CNativeSelectionRequirementsV1,
        w: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&CNativeFunctionV1, E> {
        self.check(r, w)?;
        let mut selected = false;
        for u in &r.uses {
            unit(w)?;
            selected |= u.function == id;
        }
        if !selected {
            return Err(E::SelectionMismatch);
        }
        for row in &self.declarations.resource.functions {
            unit(w)?;
            if row.id == id {
                return Ok(row);
            }
        }
        Err(E::MissingDeclaration)
    }
    /// Resolve a selected callback with its genuine native prototype.
    pub fn callback(
        &self,
        id: CallbackId,
        r: &CNativeSelectionRequirementsV1,
        w: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&CNativeCallbackV1, E> {
        self.check(r, w)?;
        let mut selected = false;
        for c in &r.callbacks {
            unit(w)?;
            selected |= *c == id;
        }
        if !selected {
            return Err(E::SelectionMismatch);
        }
        for row in &self.declarations.resource.callbacks {
            unit(w)?;
            if row.id == id {
                return Ok(row);
            }
        }
        Err(E::MissingDeclaration)
    }
    /// Resolve a selected nominal; its actual definition stays in the imported header.
    pub fn type_declaration(
        &self,
        id: NativeTypeId,
        r: &CNativeSelectionRequirementsV1,
        w: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&CNativeTypeV1, E> {
        self.check(r, w)?;
        let mut selected = false;
        for t in &r.data_types {
            unit(w)?;
            selected |= *t == id;
        }
        if !selected {
            return Err(E::SelectionMismatch);
        }
        for row in &self.declarations.resource.types {
            unit(w)?;
            if row.id == id {
                return Ok(row);
            }
        }
        Err(E::MissingDeclaration)
    }
}
