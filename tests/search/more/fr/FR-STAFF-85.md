---
title: Uploaded files are at most fifty megabytes
state: active
---
A file that a teacher uploads for a course is not larger than 50 MB.

## Scenario: A long video
- **Given** a teacher has a video of 80 MB
- **When** the teacher uploads it for a course
- **Then** the upload is refused
