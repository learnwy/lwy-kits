# ``LwyI18n``

Localization mechanics for the lwy apps; the strings stay with each product.

## Overview

LwyI18n resolves keys against the string catalogs a product registers at startup with
`L.register(bundle:)`, and applies the selected ``AppLanguage``. It holds no strings of its own,
so a product keeps its wording in its own catalog.
