---
title: A called off course takes no new bookings
state: active
---
Once a course has been cancelled, every attempt to book it shall be refused, also through a link or page opened earlier.

## Scenario: Page left open
- **Given** a customer who opened the course page before the course was called off
- **When** the customer submits the booking
- **Then** the booking is refused
