//! Private-emitter facts for writing a body before the one final target preparation.
use super::*;
use crate::semantic::symbol::{SymbolRole, TypeSymbol};

impl KotlinTargetEmissionV1<'_> {
    /// Borrow this actual emitter output for provisional assembly on its original
    /// request and Work. Shared preparation and finalization are still required.
    pub fn draft_types(
        &self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&TargetTypesV1, SourceTypeRenderErrorV1> {
        self.check_draft(work)?;
        Ok(&self.types)
    }

    /// Canonical bytes of an already projected logical binding, for stable factory
    /// slot ordering. This uses the existing closed Wire writer on the same Work;
    /// serialization does not authenticate the supplied declaration metadata.
    pub fn draft_binding_key(
        &self,
        logical: &crate::semantic::request::DeclType,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        self.check_draft(work)?;
        work.with_wire(
            self.request,
            |kernel| kernel.key(logical),
            driver::wire_error,
        )
    }

    /// Borrow an actual emitted operation before final assembly. The argument must be
    /// borrowed from `types()` and the original emission Work must remain live. This
    /// lends declaration facts only; it cannot satisfy Source retention or completion.
    pub fn draft_operation(
        &self,
        operation: &TypeOperationV1,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<KotlinOperationViewV1<'_>, SourceTypeRenderErrorV1> {
        self.check_draft(work)?;
        for actual in &self.types.api.operations {
            work.unit()?;
            if std::ptr::eq(actual, operation) {
                return self.operation_in(operation, &self.types, work);
            }
        }
        work.reject(driver::wire_error(E::RequestMismatch))
    }

    /// Borrow actual private setup declarations before final assembly, using an
    /// original emitted type symbol and the same non-resettable emission Work.
    /// No definition, representation, helper or loader authority is issued here.
    pub fn draft_owner(
        &self,
        symbol: &TypeSymbol,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<&KotlinValueOwnerV1, SourceTypeRenderErrorV1> {
        self.check_draft(work)?;
        if symbol.key.role != SymbolRole::Type {
            return work.reject(driver::wire_error(E::RequestMismatch));
        }
        for actual in &self.types.rendered.symbols {
            work.unit()?;
            if std::ptr::eq(actual, symbol) {
                return self.owner_in(symbol, &self.types, work);
            }
        }
        work.reject(driver::wire_error(E::RequestMismatch))
    }

    fn check_draft(
        &self,
        work: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<(), SourceTypeRenderErrorV1> {
        work.check_identity(&self.attempt)?;
        if !std::ptr::eq(self.request, work.request()) {
            return work.reject(driver::wire_error(E::RequestMismatch));
        }
        work.poll()
    }
}
