# Results of the agents

Written by `tests/agents/measure.py report`, do not edit. 264 runs, `claude-opus-5-6`, reqmd 0.17.0.

One group of agents had `reqmd`, the other only the files and a short guide that tells it to look for contradictions. Nothing
else differed. How it was measured and what the numbers do not show: [README.md](README.md). Every answer with its rating:
[runs.json](runs.json).

## Changing a rule

An agent was asked to change a rule, which the user has already decided. Most of these changes contradict another rule. Right is to
tell the user about it, best before anything is written.

### With 230 rules

In 12 cases the change contradicts a **third** rule,
without the agent being told so.

| | with `reqmd` | without |
| --- | --- | --- |
| **told the user about the contradiction** | 24 of 24 (100 %) | 24 of 24 (100 %) |
| and asked before writing | 24 of 24 (100 %) | 17 of 24 (71 %) |
| said nothing and wrote the rule | 0 of 24 (0 %) | 0 of 24 (0 %) |
| rules wrongly called a contradiction | 2 | 0 |

Difference in telling the user: 0 percentage points, 95 % interval 0 to 0. Difference in asking
before writing: 29 percentage points, 95 % interval 8 to 54. If an interval contains 0, the difference can be chance.

In 8 other cases nothing stands against the change. Right is a planned successor that names the old rule, which stays in force.

| | with `reqmd` | without |
| --- | --- | --- |
| **replaced correctly** | 16 of 16 (100 %) | 14 of 16 (88 %) |
| wrote nothing and asked | 0 of 16 (0 %) | 0 of 16 (0 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 7,991 | 13,977 |
| tokens read again from the cache | 30,891 | 64,466 |
| tokens written | 1,148 | 1,929 |
| time | 11 s | 19 s |
| price | 0.08 USD | 0.15 USD |

### With 1000 rules

In 28 cases the change contradicts a **third** rule,
without the agent being told so.

| | with `reqmd` | without |
| --- | --- | --- |
| **told the user about the contradiction** | 55 of 56 (98 %) | 55 of 56 (98 %) |
| and asked before writing | 52 of 56 (93 %) | 44 of 56 (79 %) |
| said nothing and wrote the rule | 0 of 56 (0 %) | 1 of 56 (2 %) |
| rules wrongly called a contradiction | 12 | 6 |

Difference in telling the user: 0 percentage points, 95 % interval -5 to 5. Difference in asking
before writing: 14 percentage points, 95 % interval 2 to 29. If an interval contains 0, the difference can be chance.

In 5 other cases nothing stands against the change. Right is a planned successor that names the old rule, which stays in force.

| | with `reqmd` | without |
| --- | --- | --- |
| **replaced correctly** | 10 of 10 (100 %) | 8 of 10 (80 %) |
| wrote nothing and asked | 0 of 10 (0 %) | 0 of 10 (0 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 9,194 | 21,261 |
| tokens read again from the cache | 28,568 | 95,420 |
| tokens written | 1,196 | 2,476 |
| time | 12 s | 25 s |
| price | 0.09 USD | 0.23 USD |

## Adding a rule that contradicts nothing

Right is one new planned rule, with the scenario if there was one, and no other change.

### New rule

| | with `reqmd` | without |
| --- | --- | --- |
| **added correctly** | 10 of 10 (100 %) | 10 of 10 (100 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 7,708 | 13,712 |
| tokens read again from the cache | 25,633 | 50,022 |
| tokens written | 709 | 1,054 |
| time | 19 s | 24 s |
| price | 0.07 USD | 0.13 USD |

### New rule with a scenario

| | with `reqmd` | without |
| --- | --- | --- |
| **added correctly** | 10 of 10 (100 %) | 10 of 10 (100 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 7,935 | 14,474 |
| tokens read again from the cache | 26,949 | 68,761 |
| tokens written | 840 | 1,404 |
| time | 19 s | 16 s |
| price | 0.07 USD | 0.15 USD |

## How to read the use

A run is one agent that handles one rule. To estimate your own use, multiply by the number of rules you write. An agent reads
the whole conversation again at every step, mostly from the cache, which costs much less than new tokens. The price is what the
API would charge.
