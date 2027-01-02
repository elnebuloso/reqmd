---
title: Every change of a booking is recorded
state: active
---
The system MUST record for every change of a booking what was changed, when and by whom.

## Scenario: Change by the office
- **Given** a confirmed booking with a telephone number
- **When** a member of the office corrects the telephone number
- **Then** the record contains the old number, the new number, the time and the member of the office
