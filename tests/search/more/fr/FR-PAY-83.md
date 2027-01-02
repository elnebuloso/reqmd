---
title: A used up discount code is rejected with a message
state: active
---
Where a discount code has expired or reached its number of uses, the customer must be told which of the two applies before any charge is made. A bare message that the code is invalid leads to calls. The office then has to look up the code to give the same answer.

## Scenario: Code without remaining uses
- **Given** a discount code whose number of uses is reached
- **When** a customer enters it
- **Then** the page says that the code has been used up
