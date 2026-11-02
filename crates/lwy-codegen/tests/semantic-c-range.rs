mod support;
#[path = "c-support/mod.rs"]
mod c_support;
use c_support::*;
use lwy_codegen::semantic::{graph::*, render::c::*, symbol::*, validate::*};
use support::*;
#[test]
fn window_ranges_have_real_pack_view_clone_and_release_bindings_without_codec_import() {
    let r = ranges();
    validate_request(&r).unwrap();
    let rendered = render_c(&r, &options()).unwrap();
    let valid = validate_request(&r).unwrap();
    for id in 44..=51 {
        let required = [
            SymbolRole::Type,
            SymbolRole::Constructor,
            SymbolRole::Accessor,
            SymbolRole::Clone,
            SymbolRole::Release,
        ]
        .map(|role| SymbolKey {
            ty: TypeId(id),
            role,
            member: None,
        });
        validate_symbols(
            &valid,
            &required,
            &rendered.symbols,
            &rendered.alias_symbols,
        )
        .unwrap();
    }
    let range_requirement = rendered
        .helper_requirements
        .iter()
        .find(|h| h.contract_id == "synthetic.C.NumericRange")
        .unwrap();
    for symbol in [
        "lwy_numeric_range_port_v1",
        "lwy_numeric_range_pack_v1",
        "lwy_numeric_range_view_v1",
    ] {
        assert!(range_requirement.symbols.iter().any(|s| s == symbol));
    }
    assert!(
        !rendered
            .helper_requirements
            .iter()
            .any(|h| h.contract_id == "synthetic.C.Codec")
    );
    let mut missing = options();
    missing
        .helpers
        .retain(|h| h.api != CHelperApi::NumericRange);
    assert_eq!(
        render_c(&r, &missing).unwrap_err().code,
        RenderRejectCode::MissingHelper
    );
}
#[test]
fn range_in_record_remains_ineligible_for_a_wire_codec() {
    let mut r = ranges();
    r.codecs.push(codec(52));
    assert_eq!(
        render_c(&r, &options()).unwrap_err().code,
        RenderRejectCode::UnsupportedCodec
    );
}

#[test]
fn range_helper_symbols_revisions_and_output_budget_are_enforced() {
    let mut r = ranges();
    let mut o = options();
    let helper = o
        .helpers
        .iter_mut()
        .find(|h| h.api == CHelperApi::NumericRange)
        .unwrap();
    helper.contract.revision.patch += 1;
    assert_eq!(
        render_c(&r, &o).unwrap_err().code,
        RenderRejectCode::ContractMismatch
    );
    let mut o = options();
    let helper = o
        .helpers
        .iter_mut()
        .find(|h| h.api == CHelperApi::NumericRange)
        .unwrap();
    helper
        .contract
        .symbols
        .retain(|s| s.id != "lwy_numeric_range_view_v1");
    r.helper_contracts = o.helpers.iter().map(|h| h.contract.clone()).collect();
    assert_eq!(
        render_c(&r, &o).unwrap_err().code,
        RenderRejectCode::MissingHelper
    );
    let mut r = ranges();
    r.limits.artifact_bytes = 1;
    assert_eq!(
        render_c(&r, &options()).unwrap_err().code,
        RenderRejectCode::Limit
    );
}
