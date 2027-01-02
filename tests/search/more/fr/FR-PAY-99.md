---
title: An instructor's bank details are changed only after a confirmation
state: active
---
A change to the bank account to which an instructor is paid must be confirmed through a link sent to the instructor's e-mail address before the next payout uses it. This protects against somebody redirecting a payout with a stolen password.

## Scenario: Unconfirmed change
- **Given** an instructor who has entered a new bank account
- **And** has not opened the confirmation link
- **When** the payout is made
- **Then** the money goes to the previous account
