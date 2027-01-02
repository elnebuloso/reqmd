---
title: An insulting comment can be hidden
state: active
---
The school needs to be able to hide a comment that insults a person. The stars of that rating still count in the average.

## Scenario: A comment is hidden
- **Given** a course has a rating with an insulting comment
- **When** the school hides the comment
- **Then** the comment is no longer shown
- **And** the stars still count in the average
