---
title: A booking during the validity of a pass counts as use
state: active
---
If the holder has made any booking during the validity of a pass, the system MUST treat the pass as used, even if that booking was cancelled later.

## Scenario: Giving back after a cancelled booking
- **Given** a pass bought 5 days ago
- **And** one booking made and cancelled since then
- **When** the holder asks to give the pass back
- **Then** the system refuses
