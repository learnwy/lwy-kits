# ``LwyUI``

Shared SwiftUI views of the lwy apps.

## Overview

LwyUI holds the presentation settings, error presentation, the status view
``ConnectFirstView``, and ``BundledReaderView``, which shows a bundled HTML document using
LwyDesign's `EmbeddedPresentation` hint. A product passes its own wording to each view.

## Error presentation

A failure reaches the screen as a ``UserFacingError``: a title and an optional message from the
string catalog, and a diagnostic code safe to show and log. `UserFacingError(error,
fallback:)` reads a ``UserFacingErrorConvertible`` error its own way; any other error gets the
surface's fallback title (or the generic one) and the error's domain and code. An error's
`localizedDescription` never reaches a view. The surface picks the presentation:
``ErrorBanner`` above the content it concerns, ``InlineErrorText`` beside the control that
failed, or `errorAlert(_:)` for a failure that interrupts.

## Page frame

A native page follows one pattern: menu item → page → a tab picker only when the page has two or
more sub-features → content. ``LwyPageFrame`` applies it in one place: it takes the page's
``LwyPageSection``s, shows a segmented picker and the selected section when there are two or
more, and the single section directly when there is only one (``LwyPageLayout`` is the rule).
It draws no title, because the workspace shell's feature heading already names the page; optional
actions sit at the trailing end of the picker row. The selection is the caller's binding when
passed, or it persists per feature in `SceneStorage`; a missing or unknown id selects the first
section. ``LwyPageFrameIdentity`` names the storage key and the accessibility identifiers
(`<feature>.sections`, `<feature>.section.<id>`, `<feature>.actions`).

The labels are the product's generated string accessors (here a product whose accessor
namespace is `AppStrings`):

```swift
LwyPageFrame(feature: "settings", label: Text(AppStrings.settingsSections), sections: [
    LwyPageSection(id: "general", title: Text(AppStrings.settingsTabGeneral)) { GeneralTab() },
    LwyPageSection(id: "capture", title: Text(AppStrings.settingsTabCapture)) { CaptureTab() },
])
```

## Topics

### Error presentation

- ``UserFacingError``
- ``UserFacingErrorConvertible``
- ``ErrorBanner``
- ``InlineErrorText``

### Page frame

- ``LwyPageFrame``
- ``LwyPageSection``
- ``LwyPageLayout``
- ``LwyPageFrameIdentity``
