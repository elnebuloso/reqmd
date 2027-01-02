---
title: The hours on a certificate count only attended sessions
state: active
---
The school needs to add up only the time at which the learner was recorded as present. A learner who missed one of ten two-hour sessions therefore sees 18 hours on the certificate.

## Scenario: One session was missed
- **Given** a course has 10 sessions of 2 hours
- **And** the learner was present at 9 of them
- **When** the certificate is issued
- **Then** it names 18 hours
