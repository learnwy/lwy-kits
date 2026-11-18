//! The navigation group vocabulary every client shares. An extension manifest places a feature
//! in one of these groups; every client orders groups as [`NavGroup::ORDER`] (the declaration
//! order, which the generated Swift `CaseIterable` order and TypeScript value list follow).
//! Wording is the product's: a client labels a group from its own catalog.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A navigation group, in navigation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum NavGroup {
    /// At-a-glance overview pages.
    Dashboard,
    /// Configuration and installation.
    Manage,
    /// Learning material and practice.
    Learn,
    /// Work tasks and evidence.
    Work,
    /// Read-only review of code in registered projects.
    Review,
    /// Runtime state: events, schedules, services.
    Runtime,
    /// Developer tools.
    Tools,
    /// Visual design tools: colour, CSS, images.
    Design,
    /// Personal productivity: timers, habits, decisions.
    Productivity,
    /// Everyday life: money, home, rest, and time.
    Life,
    /// Controls of the local device.
    Device,
    /// Experimental pages and tools under review before promotion into another group.
    Research,
    /// The built-in per-feature wiki pages (one menu item per active feature workspace).
    FeatureWiki,
}

impl NavGroup {
    /// Navigation order of the groups, shared by every client.
    pub const ORDER: [NavGroup; 13] = [
        NavGroup::Dashboard,
        NavGroup::Manage,
        NavGroup::Learn,
        NavGroup::Work,
        NavGroup::Review,
        NavGroup::Runtime,
        NavGroup::Tools,
        NavGroup::Design,
        NavGroup::Productivity,
        NavGroup::Life,
        NavGroup::Device,
        NavGroup::Research,
        NavGroup::FeatureWiki,
    ];

    /// The wire spelling (`manage`).
    pub fn as_str(self) -> &'static str {
        match self {
            NavGroup::Dashboard => "dashboard",
            NavGroup::Manage => "manage",
            NavGroup::Learn => "learn",
            NavGroup::Work => "work",
            NavGroup::Review => "review",
            NavGroup::Runtime => "runtime",
            NavGroup::Tools => "tools",
            NavGroup::Design => "design",
            NavGroup::Productivity => "productivity",
            NavGroup::Life => "life",
            NavGroup::Device => "device",
            NavGroup::Research => "research",
            NavGroup::FeatureWiki => "feature-wiki",
        }
    }

    /// The group a manifest names, or `None` for a word outside the vocabulary.
    pub fn parse(id: &str) -> Option<NavGroup> {
        NavGroup::ORDER.into_iter().find(|g| g.as_str() == id)
    }

    /// Position in [`NavGroup::ORDER`].
    pub fn rank(self) -> usize {
        NavGroup::ORDER
            .iter()
            .position(|g| *g == self)
            .expect("ORDER lists every group")
    }
}

#[cfg(test)]
mod tests {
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
}
