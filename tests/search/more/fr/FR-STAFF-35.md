---
title: Tight changes between buildings are pointed out
state: active
---
If a trainer has less than 30 minutes to get from a course in one building to a course in another, the planner marks both courses in yellow. The organiser can leave it that way, for example when the buildings are next to each other.

## Scenario: Twenty minutes across town
- **Given** a trainer teaches in the old school until 17:00
- **When** a course at 17:20 in the sports centre is given to the same trainer
- **Then** both courses are marked in yellow
