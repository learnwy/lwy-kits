# ``LwyCore``

Pure value types and logic shared by the lwy Mac and iOS apps, with no dependencies beyond the
system frameworks.

## Overview

LwyCore holds what every app needs and nothing that draws: formatting helpers, instance and
window identity, the persisted ``AppSettings``, ``LwyLog``, a per-subsystem `os.Logger` whose
privacy rule allows only static event names, error codes, and counts, the injected clock
(``LwyClock``), and the one Keychain store (``KeychainStore``).

This module knows no product: a logger is ``LwyLog/kit`` for the kit's code or ``LwyLog/app``
(the running bundle's identifier) for an app's, and a Keychain item's service is the caller's.

## Clock

Library code reads the time through a ``LwyClock`` it is given: ``LwyClock/now`` for timestamps
that are stored or shown, ``LwyClock/uptime`` for deadlines and durations, which a wall-clock
change must not stretch. ``SystemClock`` reads the device; ``FixedClock`` moves only when a test
advances it.

## Keychain

``KeychainStore`` keeps generic-password items in the data-protection keychain with an explicit
``KeychainAccessibility``, never synced to another device. A process without the keychain
entitlement falls back to the legacy keychain, and an item an earlier build left there moves to
the data-protection keychain on its first read.

## Countries

``Country/all`` is the country reference table generated from lwy-design's
`design/countries.json`: ISO 3166-1 codes, calling codes, IANA time zones, and ISO 4217
currencies for every country, plus the date order, mobile number format, and postal code
pattern where a cited source gives them. Names are not stored;
``Country/localizedName(in:)`` asks `Locale`.

## Regional settings

``RegionalSettings`` holds the person-wide regional preferences beside the language: country,
time zone, currency, units, temperature, clock, and first day of the week, each a choice of the
web vocabulary with `system` included. The choices come from the country table (codes, zones
plus `UTC`, legal tenders); ``RegionalSettings/load(_:)`` reads them from `UserDefaults` under
each ``RegionalField/storageKey``, and a stored value outside the vocabulary reads as `system`.

## Topics

### Regional settings

- ``RegionalSettings``
- ``RegionalField``
- ``MeasurementPreference``
- ``TemperaturePreference``
- ``HourCyclePreference``
- ``WeekStartPreference``

### Countries

- ``Country``
- ``CountryPhone``
- ``CountryPostal``
- ``CountryDateOrder``
- ``MobileNationalForm``

### Clock

- ``LwyClock``
- ``SystemClock``
- ``FixedClock``

### Keychain

- ``KeychainStore``
- ``KeychainAccessibility``
- ``KeychainError``
