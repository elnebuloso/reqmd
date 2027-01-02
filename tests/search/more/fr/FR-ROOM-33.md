---
title: The reminder names the door code
state: active
---
Some buildings have a door with a code lock. For a course in such a building, the reminder that goes out the day before contains the code that works on the day of the course. Nobody should have to ring the office from the pavement.

## Scenario: The code changes overnight
- **Given** the door code changes from 4711 to 8235 on 1 June
- **And** a course takes place on 1 June
- **When** the reminder is sent on 31 May
- **Then** it contains the code 8235
