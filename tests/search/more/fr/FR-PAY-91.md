---
title: Several vouchers can be used for one booking
state: active
---
A customer must be able to redeem more than one voucher against the same amount due. The vouchers are used up in the order in which they were entered.

## Scenario: Two vouchers
- **Given** an amount due of 70 EUR and two vouchers of 50 EUR
- **When** the customer enters both
- **Then** the first is used up and 30 EUR remain on the second
