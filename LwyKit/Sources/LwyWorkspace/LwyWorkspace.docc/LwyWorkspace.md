# ``LwyWorkspace``

The app shell: feature registration, navigation, and the workspace view.

## Overview

A product registers its features with the shell, which builds the registry from a supplied
catalog, owns navigation and the session, and renders ``ClientWorkspaceView``. The shell knows
no product; the features, catalog, strings, and session attachments all come from the product.

A daemon failure (`DaemonClientError`) and a connection-form failure (``ClientSessionError``)
read through LwyUI's `UserFacingError`: the daemon shows "request failed" with the refusal's
`ErrorCode` wording, matching the web app; the form shows its own message.
