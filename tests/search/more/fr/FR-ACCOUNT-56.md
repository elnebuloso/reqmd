---
title: The emergency contact is visible to the instructor only during the course period
state: active
---
Instructors can see the emergency contacts of their learners from the first to the last day of the course. Before and after that there is no reason for them to hold private phone numbers.

## Scenario: The course is over
- **Given** a course ended yesterday
- **When** the instructor opens the list of learners
- **Then** no emergency contact is shown
