---
title: Courses hit by broken equipment are shown
state: active
---
After something has been reported broken, the organiser sees which courses of the next 14 days need exactly this equipment. The list shows the date, the venue, the teacher and the number of bookings. Courses with the nearest date come first. That way we can borrow a device in time and nobody stands in front of a dead oven.

## Scenario: The projector fails
- **Given** a projector is needed by a course in 5 days and by a course in 20 days
- **When** the projector is reported broken
- **Then** only the course in 5 days is shown
