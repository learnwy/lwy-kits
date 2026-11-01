use crate::semantic::{
    graph::TypeId,
    target_resource::SupportTypeDefinitionV1,
    target_types::{TargetHelperBindingV1, TargetTypeRefV1},
};

pub(in crate::semantic::render::typescript) struct SupportNames {
    pub local: String,
    pub binding: String,
    pub wrapper: String,
    pub declaration: String,
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) enum SupportKind<'a> {
    Metadata,
    Stored,
    Alias(TypeId),
    OptionalResult {
        child: &'a TargetTypeRefV1,
        issuer: &'a TargetHelperBindingV1,
    },
    HostResult {
        value: &'a TargetTypeRefV1,
        error: &'a TargetTypeRefV1,
        issuer: &'a TargetHelperBindingV1,
    },
}
pub(in crate::semantic::render::typescript) struct SupportImage<'a> {
    pub definition: &'a SupportTypeDefinitionV1,
    pub names: &'a SupportNames,
    pub kind: SupportKind<'a>,
}
impl SupportKind<'_> {
    pub(in crate::semantic::render::typescript) fn is_result_only(&self) -> bool {
        matches!(self, Self::OptionalResult { .. } | Self::HostResult { .. })
    }
}
