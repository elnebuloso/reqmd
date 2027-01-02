---
title: An unsuitable language level leads to a notice
state: active
---
When the stated level of a participant differs from the level of a language course, the system MUST display a notice. The notice does not prevent the booking, since many participants wish to refresh earlier knowledge.

## Scenario: Level below the course
- **Given** a participant has stated level A1 in Spanish
- **When** the participant selects a Spanish course of level B1
- **Then** a notice about the different level is displayed
- **And** the participant can continue the booking
