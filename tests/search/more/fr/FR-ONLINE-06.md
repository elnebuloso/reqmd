---
title: The join button appears 15 minutes before a session
state: active
---
The client MUST enable the join button for participants 15 minutes before a session starts.

## Scenario: Too early to join
- **Given** a session that starts in 20 minutes
- **When** a participant opens the booking
- **Then** the join button is not active
