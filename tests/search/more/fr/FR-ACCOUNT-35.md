---
title: A reset link works only once
state: active
---
Users can set one new password with a reset link. A second click on the same link is rejected.

## Scenario: The link is used twice
- **Given** a user has set a new password through a reset link
- **When** the link is opened again
- **Then** no further password can be set with it
