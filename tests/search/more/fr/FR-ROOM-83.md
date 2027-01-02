---
title: A venue can be held for a course that is not published yet
state: active
---
The organiser can hold a venue for a course that is still being prepared. The hold lasts 14 days and then ends by itself, unless the course has been published by then. As long as it lasts, nobody else can plan a course there at that time. The organiser gets a message 2 days before it ends.

## Scenario: A hold runs out
- **Given** a venue has been held for an unpublished course since 1 March
- **When** 14 days have passed and the course is still not published
- **Then** the venue is free for other courses again
