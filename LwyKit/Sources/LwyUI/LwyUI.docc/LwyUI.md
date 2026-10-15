# ``LwyUI``

Shared SwiftUI views of the lwy apps.

## Overview

LwyUI holds the presentation settings, the developer tools, the status views
(``ConnectFirstView`` and ``RequestFailedBanner``), and ``BundledReaderView``, which shows a
bundled HTML document under LwyDesign's `EmbeddedPresentation` hint. A product passes its own
wording into each view.

## Page frame

A native page follows one pattern: menu item → page → a tab picker only when the page has two or
more sub-features → content. ``LwyPageFrame`` applies it in one place: it takes the page's
``LwyPageSection``s, shows a segmented picker and the selected section when there are two or
more, and the single section directly when there is one (``LwyPageLayout`` is the rule). It
draws no title, because the workspace shell's feature heading already names the page; optional
actions sit at the trailing end of the picker row. The selection is a binding the caller passes,
or persists per feature in `SceneStorage`; a missing or unknown id selects the first section.
``LwyPageFrameIdentity`` names the storage key and the accessibility identifiers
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

### Page frame

- ``LwyPageFrame``
- ``LwyPageSection``
- ``LwyPageLayout``
- ``LwyPageFrameIdentity``
