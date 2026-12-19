//! Every output renders, each generated file says it is generated, the fixtures round-trip
//! through the Rust types, and the orders clients rely on survive the schema.

use lwy_codegen::Decl;
use lwy_wire::{
    ErrorBody, ExtensionEntry, ExtensionEvent, ExtensionSnapshot, HostCancel, HostEventMessage,
    HostMethod, HostReply, HostRequest, Menu, NavGroup, OfflineCachePaths, Output, RecordListing,
    ScopedToken, StreamTicket, bundles,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

#[test]
fn every_output_renders_with_a_generated_header() {
    for output in Output::ALL {
        let text = output.render();
        let head: String = text.lines().take(3).collect::<Vec<_>>().join("\n");
        assert!(head.contains("Generated"), "{output}: {head}");
        assert!(head.contains("Do not edit"), "{output}: {head}");
        assert!(text.ends_with('\n'), "{output}");
        assert_eq!(text, output.render(), "{output} is not deterministic");
    }
}

fn round_trip<T: DeserializeOwned + serde::Serialize>(fixtures: &Value, name: &str) {
    let value = fixtures
        .get(name)
        .unwrap_or_else(|| panic!("fixture {name}"));
    let typed: T = serde_json::from_value(value.clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(&serde_json::to_value(&typed).unwrap(), value, "{name}");
}

#[test]
fn fixtures_decode_as_their_contract_types() {
    let daemon: Value = serde_json::from_str(&Output::DaemonFixtures.render()).unwrap();
    round_trip::<ErrorBody>(&daemon, "errorBody");
    round_trip::<ErrorBody>(&daemon, "errorBodyMinimal");
    round_trip::<Vec<ExtensionEntry>>(&daemon, "registry");
    round_trip::<ExtensionSnapshot>(&daemon, "snapshot");
    round_trip::<ScopedToken>(&daemon, "scopedToken");
    round_trip::<StreamTicket>(&daemon, "streamTicket");
    round_trip::<ExtensionEvent>(&daemon, "storeChanged");
    round_trip::<Vec<NavGroup>>(&daemon, "navOrder");
    round_trip::<Vec<ExtensionEntry>>(&daemon, "menuInput");
    round_trip::<Menu>(&daemon, "menu");
    let host: Value = serde_json::from_str(&Output::HostFixtures.render()).unwrap();
    round_trip::<Vec<HostMethod>>(&host, "methods");
    round_trip::<HostRequest>(&host, "callRequest");
    round_trip::<HostRequest>(&host, "cancellableCallRequest");
    round_trip::<HostCancel>(&host, "cancel");
    round_trip::<HostRequest>(&host, "storeSetRequest");
    round_trip::<HostRequest>(&host, "clipboardRequest");
    round_trip::<HostRequest>(&host, "downloadRequest");
    round_trip::<HostReply>(&host, "downloadReply");
    round_trip::<HostReply>(&host, "reply");
    round_trip::<HostReply>(&host, "failure");
    round_trip::<HostEventMessage>(&host, "event");
    let cache: Value = serde_json::from_str(&Output::OfflineCacheFixtures.render()).unwrap();
    round_trip::<OfflineCachePaths>(&cache, "paths");
    round_trip::<Vec<ExtensionEntry>>(&cache, "registry");
    let records: Value = serde_json::from_str(&Output::RecordsFixtures.render()).unwrap();
    round_trip::<RecordListing>(&records, "listing");
    round_trip::<RecordListing>(&records, "emptyListing");
}

fn variants(bundle: &lwy_codegen::Bundle, name: &str) -> Vec<String> {
    let decls = bundle.declarations().unwrap();
    let decl = decls.iter().find(|d| d.name() == name).unwrap();
    let Decl::Enum { variants, .. } = decl else {
        panic!("{name} is an enum")
    };
    variants.iter().map(|v| v.wire.clone()).collect()
}

#[test]
fn generated_enums_keep_contract_order() {
    let order: Vec<String> = NavGroup::ORDER
        .iter()
        .map(|g| g.as_str().to_owned())
        .collect();
    assert_eq!(variants(&bundles::daemon(), "NavGroup"), order);
    let methods: Vec<String> = HostMethod::ALL
        .iter()
        .map(|m| {
            serde_json::to_value(m)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(variants(&bundles::host(), "HostMethod"), methods);
    let codes: Vec<String> = lwy_wire::ErrorCode::ALL
        .iter()
        .map(|c| c.as_str().to_owned())
        .collect();
    assert_eq!(variants(&bundles::daemon(), "ErrorCode"), codes);
}

/// The parity case's menu places every input feature exactly once, and its catalog groups keep
/// the contract order (the unknown group last).
#[test]
fn menu_case_places_every_input_feature_once() {
    use bundles::menu_case::{menu, menu_input};
    let mut declared: Vec<String> = menu_input()
        .into_iter()
        .flat_map(|e| e.features)
        .map(|f| f.id)
        .collect();
    let menu = menu();
    let mut placed: Vec<String> = menu
        .groups
        .iter()
        .flat_map(|g| g.items.iter().map(|i| i.id.clone()))
        .collect();
    declared.sort();
    placed.sort();
    assert_eq!(placed, declared);
    let ranks: Vec<usize> = menu
        .groups
        .iter()
        .map(|g| g.group.map_or(usize::MAX, NavGroup::rank))
        .collect();
    assert!(ranks.is_sorted(), "groups out of contract order: {ranks:?}");
}
