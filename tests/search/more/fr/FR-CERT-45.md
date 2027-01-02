---
title: A corrected certificate replaces the old one
state: active
---
Learners who had a certificate issued again with the right spelling get a new number, and the check of the old number shows it as no longer valid. This way only one version of the document can be used.

## Scenario: A name is corrected
- **Given** a certificate was issued with a misspelled name
- **When** the school issues it again
- **Then** the new certificate has a new number
- **And** the old number is shown as no longer valid
