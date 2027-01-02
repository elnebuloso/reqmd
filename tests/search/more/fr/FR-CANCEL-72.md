---
title: The waiting list of a called off course is closed
state: active
relations:
  exception_to: [FR-WAIT-03]
---
When a course is cancelled, its waiting list shall be deleted and everyone on it informed. Open offers of a place lapse at the same moment.

## Scenario: Course with a waiting list is called off
- **Given** a course with a customer on its waiting list who holds an offer
- **When** the school calls off the course
- **Then** the offer can no longer be accepted
- **And** the customer is informed
