//! Borrow both producer versions without manufacturing direct-helper bindings.
use super::super::super::factory_source::EmittedPorts;
use crate::semantic::{graph::OriginId, target_binding_plan::*, target_types::TargetSymbol};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript::package) enum Body<'s, 'f> {
    V1(&'s GeneratedBodyPreInputsV1<'f>),
    V2(&'s GeneratedBodyPreInputsV2<'f>),
}
#[derive(Clone, Copy)]
pub(in crate::semantic::render::typescript::package) struct Definition<'a> {
    pub entry: GeneratedBodyEntryV1<'a>,
    pub signature: GeneratedBodySignatureV1<'a>,
    pub factory: &'a TargetSymbol,
    pub implementation: &'a TargetSymbol,
    pub member_path: &'a [String],
    pub ports: EmittedPorts<'a>,
    pub origin: OriginId,
}
impl<'s, 'f: 's> Body<'s, 'f> {
    pub(in crate::semantic::render::typescript::package) fn profile(
        self,
    ) -> &'f GeneratedBodyProfileV1<'f> {
        match self {
            Self::V1(body) => body.profile,
            Self::V2(body) => body.profile,
        }
    }
    pub(in crate::semantic::render::typescript::package) fn factories(
        self,
    ) -> &'f [GeneratedBodyFactoryRequirementV1<'f>] {
        match self {
            Self::V1(body) => body.factories,
            Self::V2(body) => body.factories,
        }
    }
    pub(in crate::semantic::render::typescript::package) fn len(self) -> usize {
        match self {
            Self::V1(body) => body.definitions.len(),
            Self::V2(body) => body.definitions.len(),
        }
    }
    pub(in crate::semantic::render::typescript::package) fn definitions(
        self,
    ) -> impl Iterator<Item = Definition<'f>> {
        (0..self.len()).map(move |index| match self {
            Self::V1(body) => {
                let d = &body.definitions[index];
                Definition {
                    entry: d.entry,
                    signature: d.signature,
                    factory: d.factory,
                    implementation: d.implementation,
                    member_path: d.member_path,
                    ports: EmittedPorts::Direct {
                        wrapper: d.wrapper,
                        helpers: d.helpers,
                    },
                    origin: d.origin,
                }
            }
            Self::V2(body) => {
                let d = &body.definitions[index];
                Definition {
                    entry: d.entry,
                    signature: d.signature,
                    factory: d.factory,
                    implementation: d.implementation,
                    member_path: d.member_path,
                    ports: EmittedPorts::V2 {
                        wrapper: d.wrapper,
                        helpers: d.helpers,
                    },
                    origin: d.origin,
                }
            }
        })
    }
}
