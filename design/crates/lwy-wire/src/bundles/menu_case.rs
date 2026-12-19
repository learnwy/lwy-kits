//! The menu parity case: a scrambled synthetic input and the menu the daemon must assemble from
//! it. The daemon's test assembles [`menu_input`] and expects [`menu`]; the kits' tests render
//! the generated `menu` fixture and expect the same group and item sequence, so a client that
//! re-sorts fails its gate.
//!
//! The input is the registry shape (`/api/extensions`) of two boundaries, both visible to the
//! active edition `personal`: a personal boundary `self` listed first, and the base boundary
//! `base` (edition `oss`, label `lwy`) after it. It covers every rule of the assembly: a group
//! declared late that ranks first (dashboard), base served before a boundary listed earlier, a
//! tie on `order` across boundaries, a title two boundaries share in one group (both badged),
//! base routes as local routes, and a group outside the vocabulary (kept last under the
//! boundary's label).

use crate::{
    ExtensionEntry, ExtensionFeatureEntry, FeatureUi, Menu, MenuGroup, MenuItem, NavGroup,
};
use std::collections::BTreeMap;

struct Case {
    id: &'static str,
    menu: &'static str,
    group: &'static str,
    order: i32,
    icon: &'static str,
    ui: FeatureUi,
}

fn path(id: &str, ui: FeatureUi) -> String {
    match ui {
        FeatureUi::Route => format!("/{id}"),
        FeatureUi::Static | FeatureUi::Service => format!("/ext/{id}/index.html"),
    }
}

fn input_feature(case: &Case) -> ExtensionFeatureEntry {
    ExtensionFeatureEntry {
        id: case.id.into(),
        menu: case.menu.into(),
        path: path(case.id, case.ui),
        group: case.group.into(),
        order: case.order,
        icon: Some(case.icon.into()),
        titles: BTreeMap::from([("zh-CN".to_owned(), format!("{}（中文）", case.menu))]),
        needs: "daemon".into(),
        ui: case.ui,
        offline: false,
        snapshot: None,
    }
}

fn entry(package: &str, boundary: &str, edition: &str, cases: &[Case]) -> ExtensionEntry {
    ExtensionEntry {
        id: package.into(),
        boundary: boundary.into(),
        edition: edition.into(),
        service: None,
        features: cases.iter().map(input_feature).collect(),
    }
}

/// The scrambled input: the registry entries per boundary, in config order (`self` before
/// `base`), each package's features in manifest order.
pub fn menu_input() -> Vec<ExtensionEntry> {
    use FeatureUi::{Route, Static};
    let case = |id, menu, group, order, icon, ui| Case {
        id,
        menu,
        group,
        order,
        icon,
        ui,
    };
    vec![
        entry(
            "study",
            "self",
            "personal",
            &[
                case("notes", "Notes", "plugins", 1, "document", Static),
                case("study-history", "History", "learn", 4, "history", Static),
                case("reader", "Reader", "learn", 1, "document", Static),
                case("vocab", "Vocabulary", "learn", 0, "language", Static),
            ],
        ),
        entry(
            "budget",
            "self",
            "personal",
            &[case("budget", "Budget", "life", 1, "number", Static)],
        ),
        entry(
            "lwy-tools",
            "base",
            "oss",
            &[case("json", "JSON", "tools", 1, "json", Route)],
        ),
        entry(
            "lwy-learn",
            "base",
            "oss",
            &[
                case("history", "History", "learn", 3, "history", Static),
                case("cards", "Cards", "learn", 1, "learn", Route),
                case("clock", "Clock", "dashboard", 5, "clock", Route),
            ],
        ),
    ]
}

/// The item [`menu_input`] declares as `id`, as the menu serves it: a local route or not, with
/// or without a badge.
fn item(id: &str, route: bool, badge: Option<&str>) -> MenuItem {
    let input = menu_input();
    let (entry, feature) = input
        .iter()
        .find_map(|e| e.features.iter().find(|f| f.id == id).map(|f| (e, f)))
        .unwrap_or_else(|| panic!("{id} is in the menu input"));
    MenuItem {
        id: feature.id.clone(),
        boundary: entry.boundary.clone(),
        edition: entry.edition.clone(),
        path: feature.path.clone(),
        menu: feature.menu.clone(),
        titles: feature.titles.clone(),
        icon: feature.icon.clone(),
        extension: Some(entry.id.clone()),
        route,
        badge: badge.map(str::to_owned),
    }
}

fn group(group: Option<NavGroup>, label: &str, items: Vec<MenuItem>) -> MenuGroup {
    MenuGroup {
        group,
        label: label.into(),
        items,
    }
}

/// The menu the daemon assembles from [`menu_input`] for the active edition `personal`, spelled
/// out in its final order.
pub fn menu() -> Menu {
    Menu {
        groups: vec![
            group(
                Some(NavGroup::Dashboard),
                "Dashboard",
                vec![item("clock", true, None)],
            ),
            group(
                Some(NavGroup::Learn),
                "Learn",
                vec![
                    item("vocab", false, None),
                    item("cards", true, None),
                    item("reader", false, None),
                    item("history", false, Some("lwy")),
                    item("study-history", false, Some("Self")),
                ],
            ),
            group(
                Some(NavGroup::Tools),
                "Tools",
                vec![item("json", true, None)],
            ),
            group(
                Some(NavGroup::Life),
                "Life",
                vec![item("budget", false, None)],
            ),
            group(None, "Self", vec![item("notes", false, None)]),
        ],
    }
}
