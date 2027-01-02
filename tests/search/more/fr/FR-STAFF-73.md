---
title: A trainer does not book their own course
state: active
---
A trainer cannot take a place as a participant in a course they teach themselves.

## Scenario: A trainer tries to fill the own course
- **Given** a trainer teaches the pottery course in May
- **When** the trainer tries to book the pottery course in May
- **Then** the booking is refused
