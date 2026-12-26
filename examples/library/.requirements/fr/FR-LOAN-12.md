---
title: A reserved book cannot be extended
state: active
goal: fair-access
tags: [limits]
relations:
  exception_to: [FR-LOAN-03]
---
A reader MUST NOT extend a loan while someone else has reserved the book.

## Scenario: Reserved by another reader
- **Given** Ben has borrowed a book that Anna has reserved
- **When** Ben extends his loan
- **Then** it is refused, and the due date stays the same
