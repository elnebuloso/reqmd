---
title: A participant can be told when a full list has room again
state: active
---
A participant who finds a waiting list full MUST be able to request a message for the moment at which an entry becomes available. The message does not reserve the entry. Whoever joins first receives it. The request ends as soon as the message has been sent.

## Scenario: Entry becomes available
- **Given** a waiting list holds 20 participants
- **And** a participant has requested a message
- **When** one of the 20 participants leaves the list
- **Then** the message is sent
- **And** the entry is not reserved
