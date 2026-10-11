# ``LwyWorkspace``

The app shell: feature registration, navigation, and the workspace view.

## Overview

A product registers its features with the shell, which builds the registry over an injected
catalog, owns navigation and the session, and renders ``ClientWorkspaceView``. The shell knows no
product; the features, catalog, strings, and session attachments all come from the product.
