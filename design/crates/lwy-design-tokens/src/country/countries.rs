//! Country reference data, read from `design/countries.json`.
//!
//! One row per ISO 3166-1 country or territory: the alpha-2, alpha-3, and numeric codes, the
//! E.164 calling codes, the IANA time zones, and the ISO 4217 currencies, plus the written date
//! order, the national mobile number format, and the postal code pattern where a cited source
//! states them. Names are not stored: every client asks its platform (`Intl.DisplayNames`,
//! `Locale`) at run time, so they follow the reader's language. The resource's `sources` name
//! the upstream file and release behind each field; a field a source does not give is absent.
//!
//! Validation guarantees well-formed, unique codes (rows sorted by alpha-2), well-formed zone
//! ids each owned by one country, well-formed currency and calling codes, consistent phone
//! facts (the example is a mobile length), and exactly one source per field.

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::LazyLock;

const EMBEDDED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../design/countries.json"
));

/// Every per-country field a source can own, in resource order.
pub const FIELDS: [&str; 9] = [
    "alpha2",
    "alpha3",
    "numeric",
    "callingCodes",
    "timeZones",
    "currencies",
    "dateOrder",
    "phone",
    "postal",
];

/// The whole `countries.json` resource.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Countries {
    /// The resource format version.
    pub version: u32,
    /// Where each field comes from.
    pub sources: Vec<Source>,
    /// One row per country, sorted by alpha-2 code.
    pub countries: Vec<Country>,
}

/// One upstream file and the fields taken from it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Source {
    /// A short id (`cldr`).
    pub id: String,
    /// The [`FIELDS`] this source owns.
    pub fields: Vec<String>,
    /// What was taken and how.
    pub title: String,
    /// The pinned upstream release or commit.
    pub release: String,
    /// The upstream file at that release.
    pub url: String,
}

/// One ISO 3166-1 country or territory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Country {
    /// ISO 3166-1 alpha-2 (`CN`).
    pub alpha2: String,
    /// ISO 3166-1 alpha-3 (`CHN`).
    pub alpha3: String,
    /// ISO 3166-1 numeric, three digits with leading zeros (`156`, `020`).
    pub numeric: String,
    /// E.164 country calling codes without `+`; empty when the source assigns none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calling_codes: Vec<String>,
    /// IANA time zone ids; empty for an uninhabited territory without a zone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub time_zones: Vec<String>,
    /// ISO 4217 codes of the current legal tender, the main one first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub currencies: Vec<String>,
    /// The order of day, month, and year in the common written date, where well known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_order: Option<DateOrder>,
    /// The national mobile number format, where a source is cited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<Phone>,
    /// The postal code format, where a source is cited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal: Option<Postal>,
}

/// The order of day, month, and year in a written date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum DateOrder {
    /// Day, month, year (`16/10/2026`).
    Dmy,
    /// Month, day, year (`10/16/2026`).
    Mdy,
    /// Year, month, day (`2026/10/16`).
    Ymd,
}

impl DateOrder {
    /// The wire spelling (`DMY`).
    pub fn as_str(self) -> &'static str {
        match self {
            DateOrder::Dmy => "DMY",
            DateOrder::Mdy => "MDY",
            DateOrder::Ymd => "YMD",
        }
    }
}

/// Whether a mobile number written nationally starts with the trunk prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MobileNationalForm {
    /// `0` + the national number (`07400 123456`).
    WithTrunkPrefix,
    /// The national number alone (`131 2345 6789`).
    WithoutTrunkPrefix,
}

impl MobileNationalForm {
    /// The wire spelling (`with-trunk-prefix`).
    pub fn as_str(self) -> &'static str {
        match self {
            MobileNationalForm::WithTrunkPrefix => "with-trunk-prefix",
            MobileNationalForm::WithoutTrunkPrefix => "without-trunk-prefix",
        }
    }
}

/// A country's national telephone number facts (digits only, no separators).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Phone {
    /// The national (trunk) prefix dialled before a national number (`0`).
    pub trunk_prefix: String,
    /// Possible lengths of a fixed-line national significant number.
    pub fixed_line_lengths: Vec<u8>,
    /// Possible lengths of a mobile national significant number.
    pub mobile_lengths: Vec<u8>,
    /// A regular expression (ECMAScript and ICU compatible) that a whole mobile national
    /// significant number matches.
    pub mobile_pattern: String,
    /// Whether a mobile number written nationally carries the trunk prefix.
    pub mobile_national_form: MobileNationalForm,
    /// One mobile national significant number the pattern matches.
    pub mobile_example: String,
}

/// A country's postal code format.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Postal {
    /// A regular expression (ECMAScript and ICU compatible) that a whole postal code matches.
    pub pattern: String,
    /// Postal codes the pattern matches.
    pub examples: Vec<String>,
    /// The national postal operator's lookup.
    pub lookup: String,
}

/// Why `countries.json` was rejected.
#[derive(Debug, thiserror::Error)]
pub enum CountriesError {
    /// The resource is not valid JSON or does not have the expected shape.
    #[error("countries.json is not valid: {0}")]
    Json(#[from] serde_json::Error),
    /// A value is malformed.
    #[error("countries.json: {country}: `{field}` value `{value}` is malformed")]
    Malformed {
        /// The row's alpha-2 code.
        country: String,
        /// The field.
        field: &'static str,
        /// The value as written.
        value: String,
    },
    /// A code or zone appears twice.
    #[error("countries.json: `{field}` value `{value}` appears twice")]
    Duplicate {
        /// The field.
        field: &'static str,
        /// The repeated value.
        value: String,
    },
    /// A row is not in alpha-2 order.
    #[error("countries.json: `{0}` is out of alpha-2 order")]
    Unsorted(String),
    /// A field has no source, more than one, or a source names an unknown field.
    #[error("countries.json: field `{0}` must be owned by exactly one source")]
    Source(String),
}

impl Countries {
    /// Parse and validate a `countries.json` document.
    pub fn parse(json: &str) -> Result<Countries, CountriesError> {
        let countries: Countries = serde_json::from_str(json)?;
        countries.validate()?;
        Ok(countries)
    }

    /// The row for an alpha-2 code.
    pub fn get(&self, alpha2: &str) -> Option<&Country> {
        self.countries.iter().find(|c| c.alpha2 == alpha2)
    }

    fn validate(&self) -> Result<(), CountriesError> {
        self.validate_sources()?;
        let mut alpha3 = BTreeSet::new();
        let mut numeric = BTreeSet::new();
        let mut zones = BTreeSet::new();
        let mut previous: Option<&str> = None;
        for c in &self.countries {
            let bad = |field: &'static str, value: &str| CountriesError::Malformed {
                country: c.alpha2.clone(),
                field,
                value: value.into(),
            };
            if !is_upper(&c.alpha2, 2) {
                return Err(bad("alpha2", &c.alpha2));
            }
            if previous.is_some_and(|p| p >= c.alpha2.as_str()) {
                return Err(CountriesError::Unsorted(c.alpha2.clone()));
            }
            previous = Some(&c.alpha2);
            if !is_upper(&c.alpha3, 3) {
                return Err(bad("alpha3", &c.alpha3));
            }
            if !(c.numeric.len() == 3 && is_digits(&c.numeric)) {
                return Err(bad("numeric", &c.numeric));
            }
            unique(&mut alpha3, "alpha3", &c.alpha3)?;
            unique(&mut numeric, "numeric", &c.numeric)?;
            for code in &c.calling_codes {
                if !(matches!(code.len(), 1..=3) && is_digits(code) && !code.starts_with('0')) {
                    return Err(bad("callingCodes", code));
                }
            }
            for zone in &c.time_zones {
                if !valid_zone(zone) {
                    return Err(bad("timeZones", zone));
                }
                unique(&mut zones, "timeZones", zone)?;
            }
            if let Some(code) = c.currencies.iter().find(|code| !is_upper(code, 3)) {
                return Err(bad("currencies", code));
            }
            if let Some(phone) = &c.phone {
                validate_phone(phone).map_err(|value| bad("phone", value))?;
            }
            if let Some(postal) = &c.postal {
                let well_formed = !postal.pattern.is_empty()
                    && !postal.examples.is_empty()
                    && postal.lookup.starts_with("http");
                if !well_formed {
                    return Err(bad("postal", &postal.pattern));
                }
            }
        }
        Ok(())
    }

    fn validate_sources(&self) -> Result<(), CountriesError> {
        let named: Vec<&str> = self
            .sources
            .iter()
            .flat_map(|s| s.fields.iter().map(String::as_str))
            .collect();
        if let Some(unknown) = named.iter().find(|f| !FIELDS.contains(f)) {
            return Err(CountriesError::Source((*unknown).into()));
        }
        for field in FIELDS {
            if named.iter().filter(|f| **f == field).count() != 1 {
                return Err(CountriesError::Source(field.into()));
            }
        }
        Ok(())
    }
}

/// The offending value when phone facts disagree.
fn validate_phone(phone: &Phone) -> Result<(), &str> {
    let lengths_ok = |lengths: &[u8]| {
        !lengths.is_empty()
            && lengths.windows(2).all(|w| w[0] < w[1])
            && lengths.iter().all(|l| (1..=17).contains(l))
    };
    if !(is_digits(&phone.trunk_prefix) && !phone.trunk_prefix.is_empty()) {
        return Err(&phone.trunk_prefix);
    }
    if !lengths_ok(&phone.fixed_line_lengths) || !lengths_ok(&phone.mobile_lengths) {
        return Err(&phone.mobile_pattern);
    }
    let example_len = u8::try_from(phone.mobile_example.len()).unwrap_or(u8::MAX);
    if !is_digits(&phone.mobile_example) || !phone.mobile_lengths.contains(&example_len) {
        return Err(&phone.mobile_example);
    }
    if phone.mobile_pattern.is_empty() {
        return Err(&phone.mobile_pattern);
    }
    Ok(())
}

fn unique<'a>(
    seen: &mut BTreeSet<&'a str>,
    field: &'static str,
    value: &'a str,
) -> Result<(), CountriesError> {
    if seen.insert(value) {
        Ok(())
    } else {
        Err(CountriesError::Duplicate {
            field,
            value: value.into(),
        })
    }
}

fn is_upper(s: &str, len: usize) -> bool {
    s.len() == len && s.chars().all(|c| c.is_ascii_uppercase())
}

fn is_digits(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii_digit())
}

/// `Area/Location[/Sub]`: segments of letters, digits, `_`, `-`, and `+`, each starting with a
/// letter.
fn valid_zone(zone: &str) -> bool {
    let segments: Vec<&str> = zone.split('/').collect();
    segments.len() >= 2
        && segments.iter().all(|s| {
            s.starts_with(|c: char| c.is_ascii_alphabetic())
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+'))
        })
}

pub(crate) fn embedded() -> &'static Countries {
    static COUNTRIES: LazyLock<Countries> = LazyLock::new(|| {
        Countries::parse(EMBEDDED)
            .expect("design/countries.json is validated by lwy-design-tokens tests")
    });
    &COUNTRIES
}
