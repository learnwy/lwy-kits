use lwy_codegen::semantic::{graph::*, render::rust::render_rust_v1, symbol::*, target_types::*};

pub fn run() {
    let (mut r, o, v) = super::fixture::inputs();
    let actual = render_rust_v1(&r, &o, &v).expect("valid ordinary package baseline");
    assert!(
        !actual
            .api
            .operations
            .iter()
            .any(|op| op.type_id == TypeId(430)
                && matches!(
                    op.role,
                    ValueOperationRoleV1::Make | ValueOperationRoleV1::CaseMake
                ))
    );
    assert!(
        !actual
            .rendered
            .symbols
            .iter()
            .any(|s| s.key.ty == TypeId(420)
                && s.key.role == SymbolRole::Constructor
                && s.key.member.as_deref() == Some("private"))
    );
    r.graph
        .nodes
        .iter_mut()
        .find(|n| n.id == TypeId(410))
        .unwrap()
        .derives
        .push(Derive {
            protocol: "Eq".into(),
            codec_profile: None,
        });
    assert!(
        render_rust_v1(&r, &o, &v).is_err(),
        "requested unavailable derives must reject the whole product"
    );
}
