---
title: Income from instalments counts in the month it arrives
state: active
---
The school needs each instalment to show up in the income of the month in which it was received, not all in the month of booking.

## Scenario: An instalment course
- **Given** a learner pays a course in 3 monthly instalments from March on
- **When** the school opens the income report for April
- **Then** it contains only the instalment received in April
