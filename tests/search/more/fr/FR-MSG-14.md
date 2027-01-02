---
title: A moved booking is reminded for the new date
state: active
---
If a participant moves a booking to another date, the reminder MUST follow the new date and none is sent for the old one.

## Scenario: Booking moved before the reminder
- **Given** a confirmed booking with a reminder not yet sent
- **When** the participant moves it to a later date
- **Then** one reminder is sent, a day before the later date
