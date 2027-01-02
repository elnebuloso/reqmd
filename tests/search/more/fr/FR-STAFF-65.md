---
title: Teachers change their bank details themselves
state: active
---
A teacher can change the account their fee is paid to. A change made after the 20th of a month takes effect with the payment of the following month, because the list for the bank is already being prepared.

## Scenario: New bank details on the 25th
- **Given** a teacher changes the bank account on 25 March
- **When** the fee for March is paid
- **Then** it goes to the old account
