---
title: A reserved book cannot be extended
state: active
tags: [fair-access]
relations:
  exception_to: [FR-LOAN-03]
---
A reader MUST NOT extend a loan while someone else has reserved the book.

## Scenario: Reserved by another reader
- **Given** Ben has borrowed a book
- **And** Anna has reserved it
- **When** Ben extends his loan
- **Then** it is refused
- **And** the due date stays the same
