use super::super::helper_metadata::{allocation, text};
use crate::semantic::render::cpp::pipeline::driver::wire_error;
use crate::semantic::{
    graph::*, render_control::SourceTypeRenderErrorV1, request::*,
    target_resource::TargetResourceReadErrorV1,
};
pub(in crate::semantic::render::cpp) fn signature(
    port: &str,
    charge: &mut impl FnMut(u64) -> Result<(), SourceTypeRenderErrorV1>,
) -> Result<DeclSignature, SourceTypeRenderErrorV1> {
    let (second, names, ownership, returns, result_ownership) = match port {
        "clone" => (
            None,
            &["input"][..],
            Ownership::Borrow,
            0,
            ReturnOwnership::Owned,
        ),
        "make_unit" | "make_bool" | "make_leaf" | "make_numeric" => {
            (None, &[][..], Ownership::Borrow, 0, ReturnOwnership::Owned)
        }
        "numeric_result_unary" => (
            Some("Result"),
            &["input"][..],
            Ownership::Value,
            1,
            ReturnOwnership::Value,
        ),
        "numeric_result_binary" => (
            Some("R"),
            &["left", "right"][..],
            Ownership::Value,
            2,
            ReturnOwnership::Value,
        ),
        "numeric_result_pair" => (
            Some("Result"),
            &["left", "right"][..],
            Ownership::Value,
            1,
            ReturnOwnership::Value,
        ),
        "numeric_unary" => (
            None,
            &["input"][..],
            Ownership::Value,
            0,
            ReturnOwnership::Value,
        ),
        "numeric_binary" => (
            Some("R"),
            &["left", "right"][..],
            Ownership::Value,
            0,
            ReturnOwnership::Value,
        ),
        "update" => (
            Some("Replacement"),
            &["original", "replacement"][..],
            Ownership::Borrow,
            0,
            ReturnOwnership::Owned,
        ),
        "project" => (
            Some("Child"),
            &["input"][..],
            Ownership::Borrow,
            1,
            ReturnOwnership::Owned,
        ),
        "match" => (
            Some("Boolean"),
            &["input"][..],
            Ownership::Borrow,
            1,
            ReturnOwnership::Owned,
        ),
        "make_sequence" | "make_set" => (
            Some("Child"),
            &["items"][..],
            Ownership::Borrow,
            0,
            ReturnOwnership::Owned,
        ),
        "make_map" => (
            Some("K"),
            &["keys", "mapped"][..],
            Ownership::Borrow,
            0,
            ReturnOwnership::Owned,
        ),
        "make_range" => (
            Some("I"),
            &[][..],
            Ownership::Borrow,
            0,
            ReturnOwnership::Owned,
        ),
        "compare" => (
            Some("Ordering"),
            &["left", "right"][..],
            Ownership::Borrow,
            1,
            ReturnOwnership::Value,
        ),
        "equal" => (
            Some("Boolean"),
            &["left", "right"][..],
            Ownership::Borrow,
            1,
            ReturnOwnership::Owned,
        ),
        "release" => (
            Some("Unit"),
            &["input"][..],
            Ownership::Own,
            1,
            ReturnOwnership::Value,
        ),
        _ => {
            return Err(SourceTypeRenderErrorV1::Rejected(wire_error(
                TargetResourceReadErrorV1::HelperMismatch,
            )));
        }
    };
    charge(2 + names.len() as u64)?;
    let mut type_parameters = Vec::new();
    type_parameters
        .try_reserve_exact(
            1 + usize::from(second.is_some())
                + usize::from(matches!(port, "make_map" | "numeric_result_binary")),
        )
        .map_err(|_| allocation())?;
    type_parameters.push(TypeParameterDecl {
        name: text("T", charge)?,
        bounds: vec![],
    });
    if let Some(name) = second {
        type_parameters.push(TypeParameterDecl {
            name: text(name, charge)?,
            bounds: vec![],
        });
    }
    if matches!(port, "make_map" | "numeric_result_binary") {
        type_parameters.push(TypeParameterDecl {
            name: text(if port == "make_map" { "V" } else { "Result" }, charge)?,
            bounds: vec![],
        });
    }
    let mut parameters = Vec::new();
    parameters
        .try_reserve_exact(names.len())
        .map_err(|_| allocation())?;
    for (index, name) in names.iter().enumerate() {
        parameters.push(ParameterDecl {
            name: text(name, charge)?,
            ty: DeclType::Parameter(
                if matches!(port, "make_map" | "make_set" | "make_sequence") {
                    u32::try_from(index + 1).map_err(|_| allocation())?
                } else {
                    u32::from(
                        matches!(port, "update" | "numeric_binary" | "numeric_result_binary")
                            && index == 1,
                    )
                },
            ),
            ownership,
        });
    }
    Ok(DeclSignature {
        type_parameters,
        const_parameters: vec![],
        codec_profile_parameters: vec![],
        parameters,
        returns: DeclType::Parameter(returns),
        return_ownership: result_ownership,
        call_mode: DeclCallMode::Sync,
        effects: vec![],
    })
}
