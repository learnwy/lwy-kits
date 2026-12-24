use super::*;

#[test]
fn task78_origin_index_preserves_exact_ids_and_limits() {
    use crate::semantic::render_control::*;
    let control = SourceRenderControlV1 {
        probe: &super::super::super::assembly::admission::admit::Continue,
        max_work_between_polls: 1,
    };
    let mut request = super::super::preparation_test_support::request();
    let sample = request.origins.entries[0].clone();
    request.origins.entries = [u64::MAX, 2, 14, 0]
        .into_iter()
        .map(|id| {
            let mut entry = sample.clone();
            entry.id = OriginId(id);
            entry
        })
        .collect();
    let mut work = RenderWorkV1::new(control, 1_000_000).unwrap();
    let mut k = Kernel {
        work: &mut work,
        bytes: 1_000_000,
    };
    let ids = origin_index(&request, &mut k).unwrap();
    for entry in &request.origins.entries {
        assert_eq!(indexed_origin(&ids, entry.id, &mut k), Ok(()));
    }
    assert_eq!(
        indexed_origin(&ids, OriginId(140), &mut k),
        Err(E::MissingReference)
    );
    k.tighten_steps(k.performed() + 1).unwrap();
    assert_eq!(indexed_origin(&ids, OriginId(2), &mut k), Err(E::Limit));
}
