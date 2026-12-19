//! One borrowed graph interface for bound and ordinary target transforms.
use crate::semantic::{request::*, target_types::FrameLayoutV1};

/// Checked original graph and explicit declarations, without invented library bodies.
pub(in crate::semantic) struct CheckedTargetGraphV1<'a> {
    request: &'a TypeEmissionRequest,
    #[cfg(test)]
    layouts: &'a [FrameLayoutV1],
}
impl<'a> CheckedTargetGraphV1<'a> {
    pub(in crate::semantic::target_resource) fn new(
        request: &'a TypeEmissionRequest,
        _layouts: &'a [FrameLayoutV1],
    ) -> Self {
        Self {
            request,
            #[cfg(test)]
            layouts: _layouts,
        }
    }
    /// Borrow the checked request; TypeIds retain their original request-local meaning.
    pub(in crate::semantic) fn request(&self) -> &'a TypeEmissionRequest {
        self.request
    }
    /// Real supplied public helper signatures; this is not a support-body table.
    #[cfg(test)]
    pub(in crate::semantic) fn helpers(&self) -> &'a [HelperContract] {
        &self.request.helper_contracts
    }
    /// Checked explicit frame layouts.
    #[cfg(test)]
    pub(in crate::semantic) fn layouts(&self) -> &'a [FrameLayoutV1] {
        self.layouts
    }
}
