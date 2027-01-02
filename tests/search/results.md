# Results of the search

Written by `make search`, do not edit. 48 drafts, 227 rules in force.

## What you see here

Before a new rule is written, `reqmd` shows up to 20 existing rules that could contradict it. A rule that is missing in this
list is easily overlooked. So for each draft of a new rule it was written down beforehand which existing rules have to be shown.
The tables count how many of them really are.

For example, the draft "An offered place is held for 24 hours" contradicts the rule `FR-WAIT-03`, which says 12 hours. If
`FR-WAIT-03` is the third rule in the list, it counts as found in the first 5, the first 10 and the first 20.

## How to read the numbers

- **In the first 20** matters most: for a draft in a file, everything below is not shown at all. 100 % means that no expected
  rule was missed.
- **In the first 5** says how far up they are. It matters less, as every rule shown has to be judged.
- **With search words** is how `reqmd create` and `reqmd replace` work: whoever writes the rule also names other words for the
  same things. **Without** is the search with the draft alone.
- **Held back** drafts were never looked at one by one to improve the search. If they do much worse than the others, the search
  was only tuned to the known drafts.
- With only 8 to 11 rules per kind, one rule more or less changes the share by about 10 points.

| Kind | How the draft relates to the expected rule |
| --- | --- |
| duplicate | says the same in other words |
| exception | is a special case that deviates from the rule |
| only another number | contradicts it only by a number, such as 24 instead of 12 hours |
| other domain | contradicts a rule that is mostly about another subject |
| other words | contradicts it, but uses other words for the same things |
| same words | contradicts it and uses the same words |

The numbers do not say whether an agent recognises the contradiction once it sees the rule, and they come from made-up rules.
More about the method: [README.md](README.md)

## What agents get, with 230 and with 1000 rules

`reqmd related --text` shows agents the 30 closest rules and up to 20 more of the domain of the best match. A changed
rule is harder: the query is about the rule that changes, and the expected rule is a third one that stands against the
change. All these queries were worded by agents. Some of the changes contradict two rules, and each of them is counted.

| Query for a | Rules in the set | Expected rules | In the first 10 | In the first 20 | In the first 30 | In the whole list |
| --- | --- | --- | --- | --- | --- | --- |
| new rule | 230 | 55 | 53 (96 %) | 55 (100 %) | 55 (100 %) | 55 (100 %) |
| new rule | 1000 | 55 | 49 (89 %) | 53 (96 %) | 54 (98 %) | 54 (98 %) |
| new rule against one of the 770 | 1000 | 18 | 16 (88 %) | 17 (94 %) | 18 (100 %) | 18 (100 %) |
| changed rule | 230 | 24 | 19 (79 %) | 21 (87 %) | 24 (100 %) | 24 (100 %) |
| changed rule | 1000 | 24 | 13 (54 %) | 17 (70 %) | 19 (79 %) | 24 (100 %) |
| changed rule against one of the 770 | 1000 | 20 | 14 (70 %) | 17 (85 %) | 18 (90 %) | 19 (95 %) |

The tables below are about drafts in a file and the 230 rules.

## With search words

| Expected rules | Number | In the first 5 | In the first 10 | In the first 20 |
| --- | --- | --- | --- | --- |
| **all** | 55 | 50 (90 %) | 52 (94 %) | 54 (98 %) |
| not held back | 36 | 32 (88 %) | 33 (91 %) | 35 (97 %) |
| held back | 19 | 18 (94 %) | 19 (100 %) | 19 (100 %) |
| duplicate | 8 | 8 (100 %) | 8 (100 %) | 8 (100 %) |
| exception | 9 | 8 (88 %) | 8 (88 %) | 9 (100 %) |
| only another number | 8 | 8 (100 %) | 8 (100 %) | 8 (100 %) |
| other domain | 11 | 11 (100 %) | 11 (100 %) | 11 (100 %) |
| other words | 10 | 7 (70 %) | 8 (80 %) | 9 (90 %) |
| same words | 9 | 8 (88 %) | 9 (100 %) | 9 (100 %) |

## Without search words

| Expected rules | Number | In the first 5 | In the first 10 | In the first 20 |
| --- | --- | --- | --- | --- |
| **all** | 55 | 35 (63 %) | 39 (70 %) | 44 (80 %) |
| not held back | 36 | 21 (58 %) | 25 (69 %) | 27 (75 %) |
| held back | 19 | 14 (73 %) | 14 (73 %) | 17 (89 %) |
| duplicate | 8 | 5 (62 %) | 6 (75 %) | 6 (75 %) |
| exception | 9 | 6 (66 %) | 7 (77 %) | 9 (100 %) |
| only another number | 8 | 8 (100 %) | 8 (100 %) | 8 (100 %) |
| other domain | 11 | 7 (63 %) | 8 (72 %) | 9 (81 %) |
| other words | 10 | 1 (10 %) | 1 (10 %) | 3 (30 %) |
| same words | 9 | 8 (88 %) | 9 (100 %) | 9 (100 %) |

## Each draft

The place is the position in the list that `reqmd` shows, 1 is the top. Those held back are left out.

| Kind | Draft | Expected | Place without search words | Place with them |
| --- | --- | --- | --- | --- |
| same words | A participant can book the same course more than once | FR-BOOK-04 | 2 | 1 |
| same words | A participant can be on ten waiting lists | FR-WAIT-04 | 1 | 1 |
| same words | A booking can be paid in cash | FR-PAY-24 | 1 | 2 |
| same words | The organiser can move a participant up on the waiting list | FR-WAIT-19 | 1 | 1 |
| same words | The organiser can move a participant up on the waiting list | FR-WAIT-02 | 8 | 6 |
| same words | A report names the participants | FR-REPORT-06 | 1 | 1 |
| other words | An attendee can withdraw from a class without a fee until it begins | FR-CANCEL-01 | not found | 1 |
| other words | An attendee can withdraw from a class without a fee until it begins | FR-CANCEL-02 | not found | not found |
| other words | A friend can take over the seat | FR-BOOK-19 | 3 | 1 |
| other words | Teachers know who still owes money | FR-STAFF-13 | not found | 16 |
| other words | Gift codes can be exchanged for money | FR-PAY-21 | not found | 2 |
| other words | Short secrets are fine for signing in | FR-ACCOUNT-03 | not found | 1 |
| other domain | A handling fee is kept from every refund | FR-CANCEL-01 | not found | 3 |
| other domain | A handling fee is kept from every refund | FR-CANCEL-03 | 14 | 2 |
| other domain | A handling fee is kept from every refund | FR-CANCEL-04 | 10 | 1 |
| other domain | A course can be overbooked by ten percent | FR-BOOK-02 | 1 | 2 |
| other domain | A course can be overbooked by ten percent | NFR-BOOK-02 | 4 | 5 |
| other domain | Deleting an account deletes everything | FR-ACCOUNT-13 | 4 | 1 |
| other domain | A substitute can be anyone who is free | FR-STAFF-05 | not found | 5 |
| other domain | A course can have more places than its room has seats | FR-ROOM-03 | 1 | 1 |
| only another number | An offered place is held for 24 hours | FR-WAIT-03 | 1 | 1 |
| only another number | A booking can be cancelled free of charge up to 48 hours before the course | FR-CANCEL-01 | 1 | 1 |
| only another number | A refund is paid out within 30 days | FR-PAY-03 | 1 | 1 |
| only another number | An exam is passed with fifty percent | FR-CERT-12 | 1 | 1 |
| only another number | A room stays unused for thirty minutes | FR-ROOM-05 | 1 | 1 |
| duplicate | People queueing for a sold-out course get places in the sequence they signed up | FR-WAIT-02 | not found | 1 |
| duplicate | Money returns the way it came | FR-PAY-02 | 2 | 1 |
| duplicate | The teacher notes who was there | FR-STAFF-14 | not found | 1 |
| duplicate | Too little interest means the course does not take place | FR-CANCEL-08 | 1 | 1 |
| duplicate | Advertising is only sent to those who want it | FR-ACCOUNT-21 | 10 | 2 |
| exception | Staff can book a course until it starts | FR-BOOK-05 | 7 | 1 |
| exception | Season pass holders can cancel until two hours before the course | FR-CANCEL-01 | 3 | 3 |
| exception | Season pass holders can cancel until two hours before the course | FR-CANCEL-02 | 11 | 12 |
| exception | Premium members can hold an offer for two days | FR-WAIT-03 | 1 | 1 |
| exception | Sports halls are shared by two courses | FR-ROOM-04 | 1 | 1 |
| exception | Trainees teach under supervision | FR-STAFF-05 | 1 | 1 |
