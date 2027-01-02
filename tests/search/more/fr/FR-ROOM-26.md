---
title: Seats cannot be reduced below a planned course
state: active
---
When somebody lowers the number of seats of a venue, the system first looks at all courses still to come there. If one of them has a capacity above the new number, the change is not saved. The screen then lists these courses, with date and capacity, so that they can be moved or made smaller first. We once took out six chairs and only noticed on the evening of the course.

## Scenario: Six chairs are taken out
- **Given** a course with a capacity of 14 is planned in a venue with 16 seats
- **When** the number of seats is changed to 10
- **Then** the change is not saved and the course is listed
