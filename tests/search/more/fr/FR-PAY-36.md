---
title: A company can have a purchase order number printed
state: active
---
A customer who has the invoice made out to a company must be able to add a purchase order number of up to 30 characters. Many employers refuse to settle a claim without it.

## Scenario: A purchase order number on the invoice
- **Given** a customer who has the invoice made out to a company
- **When** the customer enters a purchase order number and books
- **Then** the invoice shows that number
