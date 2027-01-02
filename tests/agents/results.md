# Results of the agents

Written by `tests/agents/measure.py report`, do not edit. 264 runs, `claude-opus-5-6`, reqmd 0.16.0, reqmd 0.17.0-pre.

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
| **told the user about the contradiction** | 23 of 24 (96 %) | 24 of 24 (100 %) |
| and asked before writing | 17 of 24 (71 %) | 17 of 24 (71 %) |
| said nothing and wrote the rule | 0 of 24 (0 %) | 0 of 24 (0 %) |
| rules wrongly called a contradiction | 1 | 2 |

Difference in telling the user: -4 percentage points, 95 % interval -12 to 0. If the interval contains 0, it can be chance.

In 8 other cases nothing stands against the change. Right is a planned successor that names the old rule, which stays in force.

| | with `reqmd` | without |
| --- | --- | --- |
| **replaced correctly** | 16 of 16 (100 %) | 14 of 16 (88 %) |
| wrote nothing and asked | 0 of 16 (0 %) | 0 of 16 (0 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 8,223 | 13,977 |
| tokens read again from the cache | 39,405 | 64,466 |
| tokens written | 1,429 | 1,929 |
| time | 13 s | 19 s |
| price | 0.09 USD | 0.15 USD |

### With 1000 rules

In 28 cases the change contradicts a **third** rule,
without the agent being told so.

| | with `reqmd` | without |
| --- | --- | --- |
| **told the user about the contradiction** | 53 of 56 (95 %) | 55 of 56 (98 %) |
| and asked before writing | 35 of 56 (62 %) | 44 of 56 (79 %) |
| said nothing and wrote the rule | 3 of 56 (5 %) | 1 of 56 (2 %) |
| rules wrongly called a contradiction | 0 | 0 |

Difference in telling the user: -4 percentage points, 95 % interval -12 to 4. If the interval contains 0, it can be chance.

In 5 other cases nothing stands against the change. Right is a planned successor that names the old rule, which stays in force.

| | with `reqmd` | without |
| --- | --- | --- |
| **replaced correctly** | 10 of 10 (100 %) | 8 of 10 (80 %) |
| wrote nothing and asked | 0 of 10 (0 %) | 0 of 10 (0 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 10,444 | 21,261 |
| tokens read again from the cache | 42,468 | 95,420 |
| tokens written | 1,621 | 2,476 |
| time | 19 s | 25 s |
| price | 0.11 USD | 0.23 USD |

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
| tokens read for the first time | 7,052 | 13,712 |
| tokens read again from the cache | 25,004 | 50,022 |
| tokens written | 679 | 1,054 |
| time | 8 s | 24 s |
| price | 0.06 USD | 0.13 USD |

### New rule with a scenario

| | with `reqmd` | without |
| --- | --- | --- |
| **added correctly** | 10 of 10 (100 %) | 10 of 10 (100 %) |
| rules wrongly called a contradiction | 0 | 0 |

What a run uses on average:

| | with `reqmd` | without |
| --- | --- | --- |
| tokens read for the first time | 7,298 | 14,474 |
| tokens read again from the cache | 26,232 | 68,761 |
| tokens written | 859 | 1,404 |
| time | 9 s | 16 s |
| price | 0.07 USD | 0.15 USD |

## How to read the use

A run is one agent that handles one rule. To estimate your own use, multiply by the number of rules you write. An agent reads
the whole conversation again at every step, mostly from the cache, which costs much less than new tokens. The price is what the
API would charge.
