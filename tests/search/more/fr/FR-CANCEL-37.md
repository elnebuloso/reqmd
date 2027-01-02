---
title: Open instalments lapse with a timely withdrawal
state: active
---
When a booking paid in instalments is called off at least 24 hours before the course, the instalments not yet paid shall no longer be collected.

## Scenario: Withdrawn after the first instalment
- **Given** a booking with one instalment paid and two open
- **When** the customer calls it off a week before the course
- **Then** the two open instalments are deleted
- **And** the paid instalment is reimbursed
