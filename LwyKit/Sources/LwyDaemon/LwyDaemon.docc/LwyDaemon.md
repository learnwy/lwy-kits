# ``LwyDaemon``

The one HTTP client the apps and the kit use to talk to the lwy daemon.

## Overview

``DaemonClient`` owns the request grammar every caller shares: a relative path on the daemon
origin, the boundary query of the web `useApi`, the bearer header, a timeout, JSON decoding, and
typed errors (``DaemonClientError``). Its transports never follow a redirect to another origin
(``RedirectPolicy``), and with a ``TLSPin`` trust only the pinned certificate.

The workspace session's credential check, the extension host (registry, snapshots, bundle
files, scoped tokens, and every call a hosted page makes), and a product's own daemon reads all
send through it. Failures are logged under `learnwy.lwy-apple` as codes and statuses only.
