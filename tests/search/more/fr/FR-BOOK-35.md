---
title: A summary is shown before a booking is submitted
state: active
---
The system MUST display a summary with the course, the date, the attending person and the total price before a booking can be submitted.

## Scenario: Summary before submission
- **Given** a participant has completed all entries for a pottery course
- **When** the participant proceeds to the last step
- **Then** the course, the date, the attending person and the total price are displayed
- **And** the booking has not been submitted yet
