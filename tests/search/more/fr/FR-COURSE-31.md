---
title: A direct link to a cancelled course says so
state: active
---
If a participant opens the saved address of a cancelled course, the client MUST show that the course is cancelled and hide the booking button.

## Scenario: Bookmarked course was cancelled
- **Given** a participant has bookmarked a course page
- **And** the organiser has cancelled the course
- **When** the participant opens the bookmark
- **Then** the page says cancelled and offers no booking
