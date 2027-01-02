---
title: A failure leaves no incomplete booking
state: active
---
A technical failure during submission MUST NOT leave a booking that is stored only in part. Either the booking exists with all its details, or it does not exist at all.

## Scenario: Failure during submission
- **Given** a participant submits a booking
- **When** the database fails before all details are stored
- **Then** no part of the booking is found after the restart
