---
title: Set-up time blocks the venue
state: active
---
A course can ask for up to 45 minutes of set-up time before it starts. The venue counts as taken during this time, and the set-up comes on top of the 15 minutes that stay free after the previous course. Set-up time never begins before the building opens.

## Scenario: A craft course needs time to set up
- **Given** a course in the workshop ends at 15:00
- **When** a craft course with 45 minutes of set-up time is planned in the workshop
- **Then** its earliest start is 16:00
