---
title: A course is rated once by each learner
state: active
---
Learners can give one rating per course they attended, not several.

## Scenario: A second rating is refused
- **Given** a learner has already rated a course
- **When** the learner tries to add another rating for it
- **Then** no second rating is stored
