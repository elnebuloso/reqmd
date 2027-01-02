---
title: An expired offer ends the entry
state: active
---
A participant who lets an offer expire MUST be removed from the waiting list of that course. The system cannot know whether the participant is still interested. Keeping the entry would delay everyone behind it again with each further place. The participant may join the list once more under the usual conditions.

## Scenario: Offer without reply
- **Given** a place was offered to the first participant on a waiting list
- **When** the holding time ends without a reply
- **Then** the participant is no longer on this waiting list
