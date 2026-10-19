# ``LwyDesign``

Theme, palette, design tokens, and icons shared with the lwy console.

## Overview

LwyDesign gives the apps the same roles, spacing, radius, and colors as the web console.
``LwyTokens`` and ``AppIcon`` are generated from lwy-design's `design/tokens.json` and
`design/icons.json`; never edit them by hand. ``AppTheme`` offers system, light, and dark, and
``EmbeddedPresentation`` passes the app's theme, palette, language, and LwyCore's
`RegionalSettings` to an embedded web document as a presentation hint.
