use super::*;

#[test]
fn a_bundle_and_its_staging_copy_share_the_bundles_directory() {
    let paths = OfflineCachePaths::for_hash("3f2a");
    assert_eq!(paths.bundle, "bundles/3f2a");
    assert_eq!(paths.staging, "bundles/.staging-3f2a");
    assert_eq!(paths.registry, "registry.json");
}
