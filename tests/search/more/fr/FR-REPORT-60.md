---
title: A rating can be changed while rating is still open
state: active
---
Learners can change their stars and their comment as long as the course can still be rated.

## Scenario: Changing the stars
- **Given** a learner rated a course that ended 5 days ago
- **When** the learner changes the rating from 3 to 4 stars
- **Then** only the 4 stars count
