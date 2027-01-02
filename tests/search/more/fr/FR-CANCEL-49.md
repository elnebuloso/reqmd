---
title: A doubled click does not cancel twice
state: active
---
Sending the same withdrawal a second time must not create a second reimbursement, credit note or e-mail. Customers on slow connections often press the button again.

## Scenario: The same request twice
- **Given** a booking that has just been withdrawn
- **When** the same withdrawal request arrives again
- **Then** no second credit note is created
