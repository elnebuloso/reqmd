---
title: A moved booking shows the date that was attended
state: active
---
The school needs to print on the certificate the dates of the course date the learner actually attended, not those of the date first booked. Otherwise an employer could check the dates against leave records and find they do not match.

## Scenario: A learner moved to another date
- **Given** a learner has moved a booking to a later date of the same course
- **And** the learner attended that later date
- **When** the certificate is issued
- **Then** it shows the days of the later date
