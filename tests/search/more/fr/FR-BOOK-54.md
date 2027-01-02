---
title: A booking for a child needs an emergency number
state: active
---
A booking for a child MUST contain a telephone number at which a parent can be reached during the course. The number in the account is often that of a landline at home. During the course, however, a parent is frequently at work or on the way. The instructor has to reach somebody without delay if the child is injured or unwell.

## Scenario: Emergency number missing
- **Given** a parent books a climbing course for a registered child
- **When** the parent leaves the emergency number empty
- **Then** the booking cannot be submitted
