---
title: The office is notified of an unsuitable room
state: active
---
When a participant who uses a wheelchair books a course in a room that has steps, the office MUST be notified on the same day. The change to another room requires planning, in particular when the building is well occupied. The notification contains the course, its date and the current room. It does not contain the note of the participant.

## Scenario: Wheelchair and a room with steps
- **Given** a drawing course is planned in a room that has steps
- **When** a participant books the course and indicates the use of a wheelchair
- **Then** the office receives a notification on the same day
