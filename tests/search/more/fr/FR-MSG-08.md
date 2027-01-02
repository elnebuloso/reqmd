---
title: A bouncing address is flagged for the office
state: active
---
If an address rejects a message permanently, the system MUST mark the account and show the mark to the office. The office can then try to reach the participant another way.

## Scenario: Mailbox no longer exists
- **Given** the address of a participant rejects mail permanently
- **When** a message to it fails
- **Then** the account is marked for the office
