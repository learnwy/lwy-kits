//! Bare and resource-backed routes share the same provisional API disposal owner.
#[cfg(test)]
use super::super::super::work::EmissionWork;
#[cfg(test)]
use crate::semantic::render_control::SourceTypeRenderErrorV1;
use crate::semantic::{
    request::OriginTable, symbol::RenderedTypes, target_resource::wire::closed_wire::*,
    target_types::*,
};

pub(in crate::semantic::render::typescript::package) struct TypeDraft {
    types: Option<TargetTypesV1>,
    pub cleanup: Cleanup,
}
impl Drop for TypeDraft {
    fn drop(&mut self) {
        if let Some(types) = self.types.take() {
            types.api.discard(&mut self.cleanup);
            drop(types.rendered);
        }
    }
}
impl TypeDraft {
    pub(in crate::semantic::render::typescript::package) fn empty(cleanup: Cleanup) -> Self {
        Self {
            types: Some(TargetTypesV1 {
                rendered: RenderedTypes {
                    files: vec![],
                    symbols: vec![],
                    alias_symbols: vec![],
                    helper_requirements: vec![],
                    origins: OriginTable {
                        schema: String::new(),
                        major: 1,
                        minor: 0,
                        snapshot: crate::semantic::graph::Digest(String::new()),
                        entries: vec![],
                        mappings: vec![],
                    },
                },
                api: TargetTypeApiV1 {
                    schema: String::new(),
                    major: 1,
                    minor: 0,
                    dialect: crate::semantic::request::Dialect::TypeScript,
                    operations: vec![],
                    frames: vec![],
                    requirements: vec![],
                },
            }),
            cleanup,
        }
    }
    pub(in crate::semantic::render::typescript::package) fn read(&self) -> &TargetTypesV1 {
        self.types.as_ref().expect("live type emission")
    }
    pub(in crate::semantic::render::typescript::package) fn write(&mut self) -> &mut TargetTypesV1 {
        self.types.as_mut().expect("live type emission")
    }
    /// Keep this owner intact through the checked lease's final poll. Only the
    /// outer ordinary driver calls publish after dropping that lease and its IR.
    #[cfg(test)]
    pub(in crate::semantic::render::typescript::package) fn publish<'r>(
        mut self,
        work: &mut impl EmissionWork<'r>,
    ) -> Result<TargetTypesV1, SourceTypeRenderErrorV1> {
        work.poll()?;
        Ok(self.types.take().expect("live type emission"))
    }
}
