---
title: An unfinished booking is kept as a draft for 24 hours
state: active
---
The entries of a booking that was not submitted MUST be kept as a draft in the account for 24 hours. Participants frequently interrupt the process to look up a date or to consult their family. The draft allows them to continue at the step they had reached. It contains only what the participant has entered.

## Scenario: Continuing an interrupted booking
- **Given** a participant left the booking process at the third step 5 hours ago
- **When** the participant opens the draft
- **Then** the booking process continues at the third step with all earlier entries
