---
title: A discount is not granted after the fact
state: active
---
A discount shall apply only to bookings made after the proof for it has been accepted.

## Scenario: Proof accepted too late
- **Given** a customer who booked before the student proof was accepted
- **When** the proof is accepted
- **Then** the amount due for that booking stays as it was
