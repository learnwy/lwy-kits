//! Generated selection calls genuine public binder families in dependency order.
use super::super::super::native_types::{NativeNamespaces, NativeType};
use crate::semantic::graph::TypeId;
pub(in crate::semantic::render::typescript) struct FamilyInput<'a> {
    pub types: &'a [NativeType<'a>],
    pub support: &'a [super::super::super::support_images::SupportImage<'a>],
    pub namespaces: NativeNamespaces<'a>,
    pub representations_name: &'a str,
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) enum FamilyMember {
    Make,
    Clone,
    Release,
    Field(u32),
    Update(u32),
    Underlying,
    Empty,
    Present,
    Ok,
    Err,
    Project,
    Equal,
    Compare,
    Hash,
    Debug,
    Case(u32),
    Tag,
    Validate,
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript) enum LeafPort {
    Profile,
    Unit,
    Family {
        ty: TypeId,
        member: FamilyMember,
    },
    Native(usize),
    Codec {
        ty: TypeId,
        request_index: usize,
        role: crate::semantic::target_types::ValueOperationRoleV1,
    },
    CodecDynamic {
        ty: TypeId,
        role: crate::semantic::target_resource::CodecRuntimeRoleV1,
    },
}
