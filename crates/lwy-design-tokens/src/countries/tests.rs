use super::*;

fn with(mutate: impl FnOnce(&mut serde_json::Value)) -> Result<Countries, CountriesError> {
    let mut doc: serde_json::Value = serde_json::from_str(EMBEDDED).unwrap();
    mutate(&mut doc);
    Countries::parse(&doc.to_string())
}

/// The row index of an alpha-2 code in the embedded resource.
fn row(alpha2: &str) -> usize {
    embedded()
        .countries
        .iter()
        .position(|c| c.alpha2 == alpha2)
        .unwrap()
}

#[test]
fn embedded_countries_cover_iso_3166_with_codes_zones_and_currencies() {
    let all = Countries::parse(EMBEDDED).unwrap();
    // The table runs from the first to the last officially assigned code (tzdb iso3166.tab), so
    // a truncated table fails here; parsing already rejects unsorted or duplicate codes.
    assert_eq!(all.countries.first().unwrap().alpha2, "AD");
    assert_eq!(all.countries.last().unwrap().alpha2, "ZW");
    let cn = all.get("CN").unwrap();
    assert_eq!((cn.alpha3.as_str(), cn.numeric.as_str()), ("CHN", "156"));
    assert_eq!(cn.calling_codes, ["86"]);
    assert_eq!(cn.time_zones, ["Asia/Shanghai", "Asia/Urumqi"]);
    assert_eq!(cn.currencies, ["CNY"]);
    assert_eq!(cn.date_order, Some(DateOrder::Ymd));
    assert_eq!(all.get("AD").unwrap().numeric, "020");
    // Shared calling codes stay on every country that uses them (NANP, +7).
    assert_eq!(all.get("CA").unwrap().calling_codes, ["1"]);
    assert_eq!(all.get("KZ").unwrap().calling_codes, ["7"]);
    // Uninhabited territories: no zone (BV, HM), no calling code, no tender (AQ).
    assert!(all.get("BV").unwrap().time_zones.is_empty());
    assert!(all.get("AQ").unwrap().calling_codes.is_empty());
    assert!(all.get("AQ").unwrap().currencies.is_empty());
    // Only the uninhabited territories lack a zone; every other country can show a local time.
    let without_zones: Vec<&str> = all
        .countries
        .iter()
        .filter(|c| c.time_zones.is_empty())
        .map(|c| c.alpha2.as_str())
        .collect();
    assert_eq!(without_zones, ["BV", "HM"]);
}

#[test]
fn the_five_named_countries_carry_phone_postal_and_date_facts() {
    let all = embedded();
    for (code, order, trunk, form) in [
        (
            "CN",
            DateOrder::Ymd,
            "0",
            MobileNationalForm::WithoutTrunkPrefix,
        ),
        (
            "US",
            DateOrder::Mdy,
            "1",
            MobileNationalForm::WithoutTrunkPrefix,
        ),
        (
            "GB",
            DateOrder::Dmy,
            "0",
            MobileNationalForm::WithTrunkPrefix,
        ),
        (
            "JP",
            DateOrder::Ymd,
            "0",
            MobileNationalForm::WithTrunkPrefix,
        ),
        (
            "DE",
            DateOrder::Dmy,
            "0",
            MobileNationalForm::WithTrunkPrefix,
        ),
    ] {
        let c = all.get(code).unwrap();
        assert_eq!(c.date_order, Some(order), "{code}");
        let phone = c.phone.as_ref().unwrap();
        assert_eq!(phone.trunk_prefix, trunk, "{code}");
        assert_eq!(phone.mobile_national_form, form, "{code}");
        assert!(!c.postal.as_ref().unwrap().examples.is_empty(), "{code}");
    }
}

#[test]
fn rejects_malformed_and_duplicate_codes() {
    let cn = row("CN");
    for (field, value) in [
        ("alpha2", "cn"),
        ("alpha3", "CH"),
        ("numeric", "15"),
        ("numeric", "15a"),
    ] {
        let err = with(|doc| doc["countries"][cn][field] = value.into()).unwrap_err();
        assert!(
            matches!(err, CountriesError::Malformed { .. }),
            "{field}: {err}"
        );
    }
    let err = with(|doc| doc["countries"][cn]["alpha3"] = "USA".into()).unwrap_err();
    assert!(matches!(
        err,
        CountriesError::Duplicate {
            field: "alpha3",
            ..
        }
    ));
    let err = with(|doc| doc["countries"][cn]["numeric"] = "840".into()).unwrap_err();
    assert!(matches!(
        err,
        CountriesError::Duplicate {
            field: "numeric",
            ..
        }
    ));
    let err = with(|doc| doc["countries"][cn]["alpha2"] = "AA".into()).unwrap_err();
    assert!(matches!(err, CountriesError::Unsorted(code) if code == "AA"));
}

#[test]
fn rejects_malformed_zones_currencies_calling_codes_and_phone_facts() {
    let cn = row("CN");
    let err = with(|doc| doc["countries"][cn]["timeZones"][0] = "Shanghai".into()).unwrap_err();
    assert!(matches!(
        err,
        CountriesError::Malformed {
            field: "timeZones",
            ..
        }
    ));
    let err = with(|doc| doc["countries"][cn]["timeZones"][0] = "Asia/Tokyo".into()).unwrap_err();
    assert!(matches!(
        err,
        CountriesError::Duplicate {
            field: "timeZones",
            ..
        }
    ));
    let err = with(|doc| doc["countries"][cn]["currencies"][0] = "cny".into()).unwrap_err();
    assert!(matches!(
        err,
        CountriesError::Malformed {
            field: "currencies",
            ..
        }
    ));
    let err = with(|doc| doc["countries"][cn]["callingCodes"][0] = "086".into()).unwrap_err();
    assert!(matches!(
        err,
        CountriesError::Malformed {
            field: "callingCodes",
            ..
        }
    ));
    let err = with(|doc| doc["countries"][cn]["phone"]["mobileExample"] = "131".into());
    assert!(matches!(
        err,
        Err(CountriesError::Malformed { field: "phone", .. })
    ));
    let err = with(|doc| doc["countries"][cn]["phone"]["mobileLengths"] = [11, 10].into());
    assert!(matches!(
        err,
        Err(CountriesError::Malformed { field: "phone", .. })
    ));
    let err = with(|doc| doc["countries"][cn]["dateOrder"] = "DYM".into()).unwrap_err();
    assert!(matches!(err, CountriesError::Json(_)));
    let err = with(|doc| doc["countries"][cn]["name"] = "China".into()).unwrap_err();
    assert!(
        matches!(err, CountriesError::Json(_)),
        "names are not stored"
    );
}

#[test]
fn every_field_has_exactly_one_source() {
    let err = with(|doc| doc["sources"][0]["fields"] = serde_json::json!([])).unwrap_err();
    assert!(matches!(err, CountriesError::Source(f) if f == "alpha2"));
    let err = with(|doc| doc["sources"][1]["fields"][0] = "alpha2".into()).unwrap_err();
    assert!(matches!(err, CountriesError::Source(f) if f == "alpha2"));
    let err = with(|doc| doc["sources"][0]["fields"][0] = "name".into()).unwrap_err();
    assert!(matches!(err, CountriesError::Source(f) if f == "name"));
}
