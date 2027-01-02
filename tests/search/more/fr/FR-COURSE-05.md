---
title: Publishing requires title, subject, price and dates
state: active
---
If the organiser publishes a course, the system MUST check that title, subject, price and at least one session date are set. If one of them is missing, the entry stays a draft and the client names the missing fields.

## Scenario: Publishing without a price
- **Given** a draft course without a price
- **When** the organiser publishes it
- **Then** the course stays a draft and the price is named as missing
