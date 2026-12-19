//! The menu every client renders (`GET /api/menu`): the daemon assembles it once from every
//! visible boundary's features, and a client draws it as served. Groups and items arrive in
//! their final order; a client renders, it never sorts. The order of an array IS the menu order,
//! so no item carries an `order`.
//!
//! The rule the daemon applies: groups follow [`NavGroup::ORDER`], with the items whose
//! manifest names no known group in one group per boundary, last, in first-seen order; items
//! follow their manifest `order`, ties broken by the boundary's served order (base first, then
//! config order) and then by manifest order; an item carries its boundary's label as a badge
//! only when another boundary's item in the same group has the same title.

use super::nav::NavGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The menu: its groups in final order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Menu {
    /// The groups, in the order a client shows them.
    pub groups: Vec<MenuGroup>,
}

/// One menu group: a catalog group, or the items of one boundary that name no known group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MenuGroup {
    /// The catalog group; a client titles and draws it from its own catalog (`group.<id>`).
    /// Absent only for a boundary's items whose manifest names no known group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<NavGroup>,
    /// The wire-language title: the catalog group's label, or the boundary's label when `group`
    /// is absent.
    pub label: String,
    /// The items, in the order a client shows them.
    pub items: Vec<MenuItem>,
}

/// One menu entry: a feature some boundary declares.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    /// The feature id, unique across boundaries.
    pub id: String,
    /// The boundary that declares the feature (`base` for the public tool's own).
    pub boundary: String,
    /// The boundary's edition (`oss`, `internal`, `personal`).
    pub edition: String,
    /// The page's absolute path on the daemon origin, with any query and fragment.
    pub path: String,
    /// The wire-language title, used when `titles` has no entry for the client's locale.
    pub menu: String,
    /// Titles by language tag.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub titles: BTreeMap<String, String>,
    /// The semantic icon id; absent when the manifest names none the vocabulary knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The extension (package) that declares the feature; hosts mint scoped tokens for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    /// `true` for a page the web app compiles itself (a local route); `false` for a page opened
    /// in the embedded host.
    pub route: bool,
    /// The boundary's label, present only when another boundary's item in the same group has
    /// the same title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
}
