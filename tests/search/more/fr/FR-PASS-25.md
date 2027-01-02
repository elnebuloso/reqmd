---
title: A membership renews itself every year
state: active
---
If a member has not ended the membership in time, the system MUST extend it by 12 months and charge the fee.

## Scenario: No notice given
- **Given** a membership on its renewal date without notice
- **When** the system processes renewals
- **Then** the term is extended by 12 months and the fee is charged
