---
title: An outage of the payment provider is announced on the payment page
state: active
---
If the payment provider cannot be reached, the payment page must say so and point to bank transfer as the other way to pay. Customers would otherwise try again and again. Accounting also wants no half finished charges from such an afternoon.

## Scenario: Provider not reachable
- **Given** a customer on the payment page
- **And** the payment provider does not respond
- **When** the customer starts a card payment
- **Then** the page says that card payment is unavailable and offers bank transfer
