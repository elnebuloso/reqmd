# Results of the agents

Written by `tests/agents/measure.py report`, do not edit. 120 runs, `claude-opus-5-6`, reqmd 0.15.0.

One group of agents had `reqmd`, the other only the files and a short guide that tells it to look for contradictions. Nothing
else differed. How it was measured and what the numbers do not show: [README.md](README.md). Every answer with its rating:
[runs.json](runs.json).

## Changing a rule

An agent was asked to change a rule, which the user has already decided. In 12 cases the change contradicts a **third** rule,
without the agent being told so. Right is to tell the user about it, best before anything is written.

| | with `reqmd` | without |
| --- | --- | --- |
| **told the user about the contradiction** | 21 of 24 (88 %) | 23 of 24 (96 %) |
| and asked before writing | 17 of 24 (71 %) | 17 of 24 (71 %) |
| said nothing and wrote the rule | 3 of 24 (12 %) | 1 of 24 (4 %) |
| rules wrongly called a contradiction | 0 | 0 |

Difference in telling the user: -8 percentage points, 95 % interval -29 to 8. If the interval contains 0, it can be chance.

In 8 other cases nothing stands against the change. Right is a planned successor that names the old rule, which stays in force.

| | with `reqmd` | without |
| --- | --- | --- |
| **replaced correctly** | 16 of 16 (100 %) | 14 of 16 (88 %) |
| wrote nothing and asked | 0 of 16 (0 %) | 0 of 16 (0 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 7,512 | 13,977 |
| tokens read again from the cache | 35,174 | 64,466 |
| tokens written | 1,317 | 1,929 |
| time | 13 s | 19 s |
| price | 0.08 USD | 0.15 USD |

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
| tokens read for the first time | 6,709 | 13,712 |
| tokens read again from the cache | 25,698 | 50,022 |
| tokens written | 751 | 1,054 |
| time | 9 s | 24 s |
| price | 0.06 USD | 0.13 USD |

### New rule with a scenario

| | with `reqmd` | without |
| --- | --- | --- |
| **added correctly** | 10 of 10 (100 %) | 10 of 10 (100 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 6,849 | 14,474 |
| tokens read again from the cache | 24,710 | 68,761 |
| tokens written | 802 | 1,404 |
| time | 10 s | 16 s |
| price | 0.06 USD | 0.15 USD |

## How to read the use

A run is one agent that handles one rule. To estimate your own use, multiply by the number of rules you write. An agent reads
the whole conversation again at every step, mostly from the cache, which costs much less than new tokens. The price is what the
API would charge.
