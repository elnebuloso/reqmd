---
title: An unanswered offer is reminded after three hours
state: active
---
A participant who has not replied to an offer MUST be reminded 3 hours after it was sent.

## Scenario: Reminder of an open offer
- **Given** an offer was sent at 09:00
- **And** the participant has not replied
- **When** it is 12:00
- **Then** the participant receives a reminder
