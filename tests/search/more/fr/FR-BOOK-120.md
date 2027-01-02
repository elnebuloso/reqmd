---
title: Filters can be combined
state: active
---
The system MUST allow several filters to be applied to the list of courses at the same time. A course is then listed only if it meets all of them. Participants who work full time typically combine an evening, a building and a level. Without a combination they would have to compare several lists by hand.

## Scenario: Two filters
- **Given** the list contains a Monday course in the evening and a Monday course in the morning
- **When** a participant filters by Monday and by evening
- **Then** only the Monday course in the evening is listed
