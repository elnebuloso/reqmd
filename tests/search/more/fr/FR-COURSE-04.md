---
title: A draft course is invisible to participants
state: active
---
If a course is still a draft, the system MUST NOT show it to participants, neither in the list nor through a direct link.

## Scenario: Direct link to a draft
- **Given** a course that is still a draft
- **When** a participant opens its address
- **Then** the course is not shown
