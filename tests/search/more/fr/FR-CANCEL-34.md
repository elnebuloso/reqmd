---
title: The e-mail about a withdrawal states the amount to be reimbursed
state: active
---
The message that confirms a cancelled booking must name the amount that is due back at that moment, including the case that it is nothing.

## Scenario: Nothing due back
- **Given** a booking that starts in three hours
- **When** the customer calls it off
- **Then** the e-mail states that the amount reimbursed is 0 EUR
