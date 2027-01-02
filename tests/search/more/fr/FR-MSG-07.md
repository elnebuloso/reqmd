---
title: A failed delivery is retried three times
state: active
---
If the mail server rejects a message temporarily, the system MUST retry it 3 times within 24 hours.

## Scenario: Mail server is briefly unavailable
- **Given** a server that rejects a message temporarily
- **When** the system sends the message
- **Then** it tries 3 more times within 24 hours
