---
title: Recovery codes are handed out with the second factor
state: active
---
Users who switch on the second factor receive 10 recovery codes, each usable once, for the day their phone is lost.

## Scenario: A lost phone
- **Given** a user has switched on the second factor and lost the phone
- **When** the user signs in with password and an unused recovery code
- **Then** the user is signed in
- **And** that code cannot be used again
