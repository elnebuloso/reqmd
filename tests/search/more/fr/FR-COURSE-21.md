---
title: Copying a course creates an empty draft
state: active
---
If the organiser copies a course, the system MUST create a draft with the same description, price and capacity. Bookings, waiting list entries, session dates and ratings are not copied, because they belong to the old run.

## Scenario: Copy of a full course
- **Given** a full course with a waiting list
- **When** the organiser copies it
- **Then** the new draft has no bookings and no waiting list entries
