---
title: The account warns before absences block booking
state: active
---
Learners who have 2 recorded absences without cancellation within a year are told in their account that one more will block new bookings for a while.

## Scenario: Two absences so far
- **Given** a learner has 2 absences without cancellation within the last year
- **When** the learner signs in
- **Then** the account says that a third one blocks new bookings
