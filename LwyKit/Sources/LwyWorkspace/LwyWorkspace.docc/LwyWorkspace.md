# ``LwyWorkspace``

The app shell: feature registration, navigation, and the workspace view.

## Overview

A product registers its features with the shell, which builds the registry over an injected
catalog, owns navigation and the session, and renders ``ClientWorkspaceView``. The shell knows no
product; the features, catalog, strings, and session attachments all come from the product.

A daemon failure (`DaemonClientError`) and a connection-form failure (``ClientSessionError``)
read through LwyUI's `UserFacingError`: "request failed" with the refusal's `ErrorCode` wording,
the same as the web app's, or the form's own message.
