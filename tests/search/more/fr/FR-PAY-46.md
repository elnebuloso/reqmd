---
title: Rounding differences go into the first instalment
state: active
---
Where the amount cannot be split into three equal parts, the first instalment must take the remaining cents and the other two shall be equal.

## Scenario: An amount that does not divide evenly
- **Given** an amount due of 400 EUR
- **When** the customer chooses instalments
- **Then** the instalments are 133.34 EUR, 133.33 EUR and 133.33 EUR
