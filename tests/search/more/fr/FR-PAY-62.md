---
title: A transfer that is too small does not confirm the booking
state: active
---
If the amount transferred is lower than the amount due, the booking must not be confirmed, and the customer shall be told by e-mail how much is missing. This happens mostly where a bank abroad takes its own charge out of the money. The message repeats the bank details and the reference.

## Scenario: Too little transferred
- **Given** a booking with an amount due of 60 EUR
- **When** 50 EUR arrive with its booking number
- **Then** the booking is not confirmed
- **And** the customer is told that 10 EUR are missing
