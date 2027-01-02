---
title: Optional messages are not sent at night
state: active
---
If a message is a newsletter, an invitation to rate, a notice about a favourite or a reminder about a pass, the system MUST NOT send it between 21:00 and 07:00. It is queued until 07:00.

## Scenario: Invitation due late in the evening
- **Given** a course that ends at 22:00
- **When** the invitation to rate is created
- **Then** it is sent at 07:00
