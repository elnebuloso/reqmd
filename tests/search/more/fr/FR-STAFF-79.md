---
title: Leaving early is entered with the time
state: active
---
If a participant leaves before the end, the trainer enters the minutes they were there, so that the hours on the certificate are right.

## Scenario: A participant leaves at half-time
- **Given** a session lasts 120 minutes
- **When** a participant leaves after 60 minutes
- **Then** the trainer enters 60 minutes for this participant
