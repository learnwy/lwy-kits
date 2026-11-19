use super::*;
#[test]
fn source_storage_copy_keeps_values_and_rejects_depth_before_partial_tree_escape() {
    let storage = BindingSourceStorageV1::new(100, 3).unwrap();
    let value = storage.own(DeclType::Tuple(vec![
        DeclType::Parameter(7),
        DeclType::Tuple(vec![DeclType::SelfType]),
    ]));
    let copy = storage.copy(&*value).unwrap();
    assert_eq!(*copy, *value);
    let shallow = BindingSourceStorageV1::new(100, 1).unwrap();
    assert!(matches!(shallow.copy(&*value), Err(Error::Limit)));
    assert!(matches!(
        BindingSourceStorageV1::new(usize::MAX, 1),
        Err(Error::Limit)
    ));
}
#[test]
fn source_storage_drops_deep_and_wide_trees_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            let storage = BindingSourceStorageV1::new(20_001, 100).unwrap();
            let mut deep = DeclType::SelfType;
            for _ in 0..10_000 {
                deep = DeclType::Tuple(vec![deep]);
            }
            let deep = storage.own(deep);
            let wide = storage.own(DeclType::Tuple(
                (0..10_000).map(DeclType::Parameter).collect(),
            ));
            drop(deep);
            drop(wide);
        })
        .unwrap()
        .join()
        .unwrap();
}
