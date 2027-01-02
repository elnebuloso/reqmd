---
title: Capacity cannot drop below the seats already taken
state: active
---
If the organiser lowers the capacity, the system MUST reject any value below the number of confirmed bookings, provisional bookings and seats held for an offer. Nobody loses a seat through an edit.

## Scenario: Capacity below taken seats
- **Given** a course with 10 confirmed bookings and 1 held offer
- **When** the organiser sets the capacity to 10
- **Then** the change is rejected
