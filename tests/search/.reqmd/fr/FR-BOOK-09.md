---
title: A provisional booking expires after 30 minutes
state: active
relations:
  uses: [FR-BOOK-03]
replaces: [FR-BOOK-08]
---
A provisional booking MUST be removed if no payment has been received 30 minutes after it was made.

## Scenario: Not paid in time
- **Given** Ben made a provisional booking 31 minutes ago
- **And** no payment has been received
- **When** the expiry check runs
- **Then** his booking is removed
- **And** the place is free again
