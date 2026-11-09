//! Select the corresponding original-facts owner for each Codec producer version.
use super::*;

pub(super) struct Names {
    pub(super) request_index: u32,
    pub(super) program: String,
    pub(super) run: String,
    pub(super) value: String,
    pub(super) encode: String,
    pub(super) decode: String,
    pub(super) to_json: String,
    pub(super) from_json: String,
    pub(super) schema: String,
    pub(super) version: String,
}
pub(super) fn named<'a>(
    tokens: &mut Tokens<'a>,
    name: &'a str,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    tokens.identifier(name, owner)
}
pub(super) fn profile<'a>(
    tokens: &mut Tokens<'a>,
    ty: &NativeType<'a>,
    owner: &mut SourceTargetWorkV1<'_, '_>,
) -> Result<(), SourceTypeRenderErrorV1> {
    let StorageIr::Codec { profile, .. } = &ty.source.storage else {
        return owner.reject(mismatch());
    };
    codec_profile_argument(tokens, profile, owner)
}

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript::package) enum CodecBody<'a, 'b> {
    V1(&'a GeneratedBodyPreInputsV1<'b>),
    V2(&'a GeneratedBodyPreInputsV2<'b>),
}
impl CodecBody<'_, '_> {
    pub(super) fn is_v2(self) -> bool {
        matches!(self, Self::V2(_))
    }
    pub(super) fn family_key(
        self,
        prepared: &PreparedTargetBindingV1<'_>,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<Vec<u8>, SourceTypeRenderErrorV1> {
        match self {
            Self::V1(body) => prepared.original_codec_family_key_with_work_v1(body, owner),
            Self::V2(body) => prepared.original_codec_family_key_with_work_v2(body, owner),
        }
    }
    pub(super) fn keys(
        self,
        prepared: &PreparedTargetBindingV1<'_>,
        index: usize,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<[Vec<u8>; 7], SourceTypeRenderErrorV1> {
        match self {
            Self::V1(body) => prepared.original_codec_keys_with_work_v1(body, index, owner),
            Self::V2(body) => prepared.original_codec_keys_with_work_v2(body, index, owner),
        }
    }
    pub(super) fn origins(
        self,
        projection: &CodecProjectionV1,
        owner: &mut SourceTargetWorkV1<'_, '_>,
    ) -> Result<[OriginId; 7], SourceTypeRenderErrorV1> {
        match self {
            Self::V1(body) => spans::origins(projection, body, owner),
            Self::V2(body) => spans::origins_v2(projection, body, owner),
        }
    }
}
