//! Synthetic source declarations retain real binder kinds and exact callable metadata.
use crate::semantic::{graph::*, request::*, target_resource::*};

fn declaration(
    symbol: &RenderSymbolId,
    parameters: &[&str],
    lengths: &[&str],
) -> DeclarationBindingV1 {
    DeclarationBindingV1 {
        symbol: symbol.clone(),
        origin: OriginId(1),
        body: DeclarationBodyV1::Type {
            type_parameters: parameters
                .iter()
                .map(|name| TypeParameterDecl {
                    name: (*name).into(),
                    bounds: vec![],
                })
                .collect(),
            const_parameters: lengths
                .iter()
                .map(|name| ConstParameterDecl {
                    name: (*name).into(),
                })
                .collect(),
            codec_profile_parameters: vec![],
        },
    }
}

pub(super) fn resource(
    boolean: &RenderSymbolId,
    unit: &RenderSymbolId,
    array: &RenderSymbolId,
    result: &RenderSymbolId,
    size_error: &RenderSymbolId,
    function: &RenderSymbolId,
    signature: &DeclSignature,
) -> TargetResourceInputsV1 {
    let mut declarations = vec![
        declaration(boolean, &[], &[]),
        declaration(unit, &[], &[]),
        declaration(array, &["T"], &["N"]),
        declaration(result, &["T", "E"], &[]),
        declaration(size_error, &[], &[]),
    ];
    declarations.push(DeclarationBindingV1 {
        symbol: function.clone(),
        origin: OriginId(1),
        body: DeclarationBodyV1::Callable {
            signature: signature.clone(),
        },
    });
    TargetResourceInputsV1 {
        declarations,
        support_types: vec![],
    }
}
