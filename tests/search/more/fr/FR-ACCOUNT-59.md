---
title: A refund is still paid after the account is deleted
state: active
---
Former learners get money that was due to them when they deleted the account, on the way they had paid.

## Scenario: Deletion with a refund pending
- **Given** a refund for a cancelled booking has not been paid out yet
- **And** the user deletes the account
- **When** the refund is paid out
- **Then** it goes to the payment method used for the booking
