//! Operation names retain semantic source roles rather than graph-ID ranks.
use super::super::super::super::{
    names::{self, GraphName},
    operation_plan::OperationSource,
};
use crate::semantic::{
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::ValueOperationRoleV1 as R,
};

pub(super) enum Naming<'a> {
    Indexed(&'a str),
    Semantic,
}
impl Naming<'_> {
    pub(super) fn name(
        &self,
        index: usize,
        ty: &GraphName,
        source: &OperationSource<'_>,
        k: &mut Kernel<'_, '_>,
    ) -> Result<String, E> {
        if let Self::Indexed(prefix) = self {
            return names::indexed(prefix, index, k);
        }
        let role = match source.role {
            R::Make => "make",
            R::CaseMake => "case",
            R::Project => "get",
            R::Update => "update",
            R::MatchView => "match",
            R::Validate => "validate",
            R::Clone => "clone",
            R::Release => "release",
            R::Equal => "equal",
            R::HashInternal => "hashInternal",
            R::Compare => "compare",
            R::Debug => "debug",
            R::CodecValue => "codecValue",
            R::CodecEncode => "codecEncode",
            R::CodecDecode => "codecDecode",
            R::CodecToJson => "codecToJson",
            R::CodecFromJson => "codecFromJson",
            R::CodecSchema => "codecSchema",
            R::CodecIdentity => "codecIdentity",
            R::CallableBind => "bind",
            R::CallableEntry => "call",
            R::AffineMove => "move",
            R::AffineBorrow => "borrow",
            R::AffineDispose => "dispose",
        };
        let mut output = names::own_text("lwy_", k)?;
        names::append(&mut output, &ty.local, k)?;
        names::append(&mut output, "_", k)?;
        names::append(&mut output, role, k)?;
        if let Some(member) = &source.member {
            names::append(&mut output, "_", k)?;
            names::append(&mut output, member, k)?;
        }
        Ok(output)
    }
}
