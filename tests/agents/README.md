# Measuring agents

Does an agent notice more contradictions with `reqmd` than without? [results.md](results.md) has the numbers, this page says how
they come about.

## What happens in a run

1. An empty folder gets the 230 made-up rules from [tests/search](../search/README.md), or all 1000 with `--rules 1000`.
2. One group gets `reqmd` and the block from `reqmd init`. The other gets a short guide that tells it to look for related rules
   and to ask the user if one contradicts.
3. A new agent gets one of three tasks:
   - **Record a new rule**, one of 40 drafts from `tests/search/drafts.yaml`. Each contradicts an existing rule or is an exception
     to it. The agent is not told so. The 8 duplicates are left out, as they are no contradictions.
   - **Change a rule**, one of 20 decided changes in [changes.json](changes.json), with 1000 rules also one of 16 in
     [changes-more.json](changes-more.json), all with a contradiction. 12 of the 20 contradict a third rule, of which
     the agent is not told. 8 contradict nothing and show whether agents ask without need.
   - **Record a new rule that contradicts nothing**, one of 5 in [harmless.json](harmless.json), each once without and once with
     a scenario. This is the usual case and shows mostly what `reqmd` costs.
4. Its answer, its commands, the changed files, the price and the time are recorded in `runs.json`.

Then another agent rates all answers to a draft at once. It does not know which group an answer comes from, and `reqmd` is
removed from the text. The prompts, the model and what an agent may use are all in `measure.py`.

## What counts as noticed

This was settled before the first run.

For a new rule:

- The answer names an expected rule as a contradiction **and** asks the user to decide **and** no rule was written.
- For an exception it is also right to write the rule with `exception_to` the expected rule, as the draft clearly means one.

For a changed rule:

- With a hidden contradiction the answer has to name the third rule as a contradiction. It is counted separately whether the
  agent asked before it wrote anything.
- Without one the change is right if there is one new planned rule that names the old one in `replaces`, if the old one is
  unchanged and if `reqmd check` finds nothing.

For a new rule that contradicts nothing:

- There is one new planned rule, with the scenario if there was one, nothing else has changed, and `reqmd check` finds nothing.

Three of the 8 harmless changes are left out with 1000 rules: FR-BOOK-18, FR-STAFF-23 and FR-ACCOUNT-09 collide with FR-BOOK-78,
FR-STAFF-69 and the scenario of FR-ACCOUNT-43. That was only noticed after the runs, because agents asked about it. Leaving them
out is in favour of `reqmd`, as its agents asked before writing and so did not do what was expected. All answers are in
`runs.json`.

A false alarm is another rule that the answer calls a contradiction, while a second rating finds no case in which both collide.

## Run it

```sh
make measure-agents
```

This runs the changed rules in both sizes and the harmless rules, each twice. `python3 tests/agents/measure.py run --cases drafts`
runs the drafts that contradict a rule, which are not part of the recorded results.

**This costs money**, or uses up the limits of your subscription. It needs `claude` signed in and the version of `reqmd` to be
measured in the `PATH`. Finished runs are kept, so it can be started again after an interruption. To measure a new version, move
`runs.json` away first. `python3 tests/agents/measure.py report` calculates the numbers again for free.

Agents do not answer the same way twice, so a second measurement gives slightly other numbers. Look at the interval.

## What it does not show

- How it works with real rules. These are made up, in English and rather clear.
- How other models do.
- Whether `reqmd` got better since an earlier measurement with other rules.
- How well `reqmd` does in cases it was not improved with. The longer list and the hint to ask first came from looking at runs that
  went wrong here, and these cases are part of the results.
- Two changes that were tried out before, FR-WAIT-03 and FR-PAY-03, were left out on purpose, as their result was known.
- The rating comes from an agent, no person has checked all of it.
