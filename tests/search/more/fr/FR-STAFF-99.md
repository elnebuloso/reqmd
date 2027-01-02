---
title: A trainer checks in before the course
state: active
---
The trainer checks in on the phone when they arrive at the venue. If nobody has checked in 10 minutes before the start, the office gets an alert and can call. This gives us a chance to send somebody over or at least to go down and talk to the people at the door. For an online course, entering the online classroom counts as checking in.

## Scenario: Nobody has arrived yet
- **Given** a course starts at 18:00
- **When** no trainer has checked in by 17:50
- **Then** the office gets an alert
