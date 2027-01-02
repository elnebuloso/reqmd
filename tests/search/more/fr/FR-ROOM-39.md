---
title: Equipment with an overdue inspection is not available
state: active
---
Once the inspection date of a device has passed, the device no longer counts as available. It comes back into the list as soon as a new inspection has been entered.

## Scenario: The inspection of a sewing machine is overdue
- **Given** the inspection of a sewing machine was due yesterday
- **When** the organiser looks for venues with a sewing machine today
- **Then** this machine is not counted
