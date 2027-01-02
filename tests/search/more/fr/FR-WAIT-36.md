---
title: Participants move up when somebody leaves
state: active
---
When a participant leaves a waiting list, everyone behind them MUST move up by one position.

## Scenario: Third participant leaves
- **Given** a waiting list with 5 participants
- **When** the participant at position 3 leaves
- **Then** the participants at positions 4 and 5 are at positions 3 and 4
