---
title: Joining requires a signed-in user
state: active
---
If somebody opens a join link without being signed in to an account with access, the system MUST NOT let them into the session. A forwarded link is therefore of no use.

## Scenario: Link forwarded to a friend
- **Given** a join link sent on to a person without a booking
- **When** that person opens it and signs in
- **Then** they are not let into the session
