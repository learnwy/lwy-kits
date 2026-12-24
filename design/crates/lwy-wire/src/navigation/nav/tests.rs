use super::*;

#[test]
fn wire_spelling_matches_serde_and_parse() {
    for (rank, group) in NavGroup::ORDER.into_iter().enumerate() {
        assert_eq!(serde_json::to_value(group).unwrap(), group.as_str());
        assert_eq!(NavGroup::parse(group.as_str()), Some(group));
        assert_eq!(group.rank(), rank);
    }
    assert_eq!(NavGroup::parse("dashboard"), Some(NavGroup::Dashboard));
    assert_eq!(
        NavGroup::parse("productivity"),
        Some(NavGroup::Productivity)
    );
    assert!(NavGroup::Tools.rank() < NavGroup::Design.rank());
    assert!(NavGroup::Design.rank() < NavGroup::Productivity.rank());
    assert_eq!(NavGroup::parse("life"), Some(NavGroup::Life));
    assert!(NavGroup::Productivity.rank() < NavGroup::Life.rank());
    assert_eq!(NavGroup::ORDER[0], NavGroup::Dashboard);
    assert_eq!(NavGroup::parse("Manage"), None);
    assert_eq!(NavGroup::parse("plugins"), None);
}
