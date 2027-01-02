---
title: A booking after a cancellation gets a new number
state: active
---
A participant who books a course again after having cancelled it MUST receive a new booking number. The earlier booking remains a completed case of its own, with its own payment and its own refund. Mixing both cases under one number has caused errors in accounting. The participant therefore sees two entries in the history.

## Scenario: Second booking after a cancellation
- **Given** a participant has cancelled booking 4711 for a cheese making course
- **When** the participant books the same course again
- **Then** the new booking has a number other than 4711
- **And** booking 4711 is still shown as cancelled
