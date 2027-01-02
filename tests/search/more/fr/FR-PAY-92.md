---
title: A reimbursed voucher share goes back onto the voucher
state: active
---
When a booking that was settled partly by voucher is reimbursed, the voucher share shall be credited to the same code and the rest returned to the card.

## Scenario: Mixed payment reimbursed
- **Given** a booking of 80 EUR paid with 30 EUR from a voucher and 50 EUR by card
- **When** the booking is called off three days before the course
- **Then** 30 EUR are credited to the voucher and 50 EUR go back to the card
