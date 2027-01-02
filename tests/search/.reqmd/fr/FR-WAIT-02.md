---
title: The waiting list is served in the order of joining
state: active
tags: [fair-access]
relations:
  uses: [FR-WAIT-01]
---
A free place MUST be offered to the participant who joined the waiting list first.

## Scenario: Two participants waiting
- **Given** Anna joined the waiting list before Ben
- **When** a place becomes free
- **Then** the place is offered to Anna
