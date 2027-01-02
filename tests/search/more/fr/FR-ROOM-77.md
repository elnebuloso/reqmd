---
title: A series skips days on which the building is shut
state: active
---
When the dates of a series are created, no session is put on a day on which the building is shut. The session moves to the end of the series instead, so participants still get the full number. The organiser sees the new last date before saving.

## Scenario: A public holiday falls into the series
- **Given** a series of 8 sessions runs every Monday
- **And** the building is shut on the third Monday
- **When** the dates are created
- **Then** the series has 8 sessions and ends one week later
