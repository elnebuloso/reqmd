---
title: Every reimbursement of a booking has a credit note
state: active
---
Each reimbursement of an invoiced booking must be documented by a credit note. The credit note is created when the reimbursement is ordered, so that the books never show money leaving without a voucher of accounting behind it.

## Scenario: Credit note for a withdrawal
- **Given** an invoiced booking
- **When** a reimbursement is ordered for it
- **Then** a credit note naming the invoice is created
