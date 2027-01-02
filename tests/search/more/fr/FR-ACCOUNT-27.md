---
title: A confirmation link for a new account is valid for two days
state: active
---
Users can confirm the e-mail address of a new account through the link within 48 hours. After that the link no longer works.

## Scenario: An old link
- **Given** an account was registered 3 days ago and not confirmed
- **When** the confirmation link is opened
- **Then** the address is not confirmed
