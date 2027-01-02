---
title: A certificate can still be checked after the account is deleted
state: active
---
Former learners can keep using a printed certificate after deleting their account, because the school keeps what is needed to confirm that the number is genuine.

## Scenario: The account is gone
- **Given** a learner has a valid certificate
- **And** the learner has deleted the account
- **When** an employer checks the number
- **Then** the certificate is shown as genuine
