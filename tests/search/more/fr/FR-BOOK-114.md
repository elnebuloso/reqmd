---
title: A full course shows other dates
state: active
---
The page of a full course MUST show other dates of the same course that still have free places.

## Scenario: Another date is available
- **Given** the bread baking course on 4 May is full
- **And** the same course on 18 May has 3 free places
- **When** a participant opens the page of the course on 4 May
- **Then** the date of 18 May is shown
