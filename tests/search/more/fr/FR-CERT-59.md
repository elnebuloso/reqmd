---
title: Cancelling a course booking withdraws the exam sign-up
state: active
---
Learners who cancel their booking are removed from the list for the exam of that course without having to do anything else.

## Scenario: A booking is cancelled
- **Given** a learner is signed up for the exam of a booked course
- **When** the learner cancels the booking
- **Then** the learner is no longer on the exam list
