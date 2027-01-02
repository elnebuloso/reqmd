---
title: Messages for a child go to the parent account
state: active
---
If a booking is for a child, the system MUST address all messages about it to the parent account and name the child in the text.

## Scenario: Reminder for a booked child
- **Given** a parent has booked a course for a child
- **When** the reminder is due
- **Then** the parent receives it and it names the child
