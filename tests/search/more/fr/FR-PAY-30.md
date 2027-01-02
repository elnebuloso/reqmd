---
title: An invoice names the booking number
state: active
---
The booking number must appear on every invoice.

## Scenario: Booking number on the invoice
- **Given** a customer with a confirmed booking
- **When** the invoice is created
- **Then** the invoice shows the booking number of that booking
