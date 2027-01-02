---
title: A booking is provisional until it is paid
state: active
---
A booking MUST stay provisional until its payment has been received. Only then it becomes a confirmed booking.

## Scenario: Payment arrives
- **Given** Ben has a provisional booking
- **When** his payment is received
- **Then** the booking is confirmed
