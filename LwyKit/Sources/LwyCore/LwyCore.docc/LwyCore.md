# ``LwyCore``

Pure value types and logic shared by the lwy Mac and iOS apps, with no dependencies.

## Overview

LwyCore holds what every app needs and nothing that draws: formatting helpers, instance and
window identity, the persisted ``AppSettings``, the logic behind the developer tools, and
``LwyLog``, a per-subsystem `os.Logger` whose privacy rule allows only static event names, error
codes, and counts.

The product passes every product-specific value in, such as its logging subsystem; this module
knows no product.
