---
title: Rejoining starts at the end
state: active
---
A participant who left a waiting list and joins it again MUST be placed at its end.

## Scenario: Joining again
- **Given** a participant at position 2 has left a waiting list
- **And** 6 participants remain on it
- **When** the participant joins the list again
- **Then** the participant is at position 7
