---
title: An unpaid renewal suspends the membership
state: active
---
If the renewal fee has not been received 14 days after it was due, the system MUST suspend the member benefits. Bookings that were already made keep their price. The benefits return on the day the fee arrives.

## Scenario: Fee still missing
- **Given** a renewal fee that was due 14 days ago
- **When** it has not been received
- **Then** the member benefits are suspended
