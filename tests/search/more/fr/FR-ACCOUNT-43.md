---
title: A warning comes before the session ends
state: active
---
Users can see a warning 2 minutes before they are signed out for inactivity and can stay signed in with one click. Someone filling in a long address form should not lose it.

## Scenario: Staying signed in
- **Given** a user has been inactive for 28 minutes
- **When** the warning appears and the user chooses to stay
- **Then** the session continues
