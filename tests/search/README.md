# Measuring the search

`reqmd related` has to show the rules a new one could contradict, and a rule it does not show is easily overlooked. Here it is
measured how well that works. The rules are about a made-up course booking, so everybody can repeat the measurement.

- `.requirements/`: 230 rules. Try it yourself in this folder, for example with `reqmd related FR-CANCEL-01`.
- `drafts.yaml`: drafts of new rules, and for each the rules in force that should be shown because they contradict the draft, say
  the same or are the rule it makes an exception to.
- `search_words` in `drafts.yaml`: what an agent passes to `--search-words`. An agent named them for each draft in January 2027.
  It saw only the drafts and `config.yaml`, neither the rules nor the expectations. Of two agents tried, the one with the weaker
  result was taken.
- `queries.yaml`: what agents really searched for in the [measurement of the agents](../agents/README.md), and the rule they had
  to find.
- `results.md`: at which place the expected rules appear, with and without the search words.

## Run it

```sh
make search
```

The same version always gives the same result. `make test` fails if the result is no longer the one in `results.md`. Then run
`make search`, look at the diff and commit it only if the change is wanted.

## Keep it honest

- Write down what you expect before you measure. Correct an expectation only if it is wrong, never because the search misses it.
- Drafts with `held_back: true` are only counted in the totals. Do not look at their single places to improve the search. If the
  other drafts get better and these do not, the search was only tuned to the drafts.
- Never write or improve `search_words` while knowing the rules. For a new draft ask an agent that cannot see them.
- New rules and drafts change the numbers. Commit them apart from changes to the search, so that results stay comparable.

In January 2027 two agents with different models read all rules and drafts without knowing the expectations. Each of them named all
55 expected rules. One rule that both found missing was added, one that both called arguable was removed, and two titles that did
not fit their text were changed. No person has checked the expectations yet.

## What it does not show

- Whether an agent recognises a contradiction that is shown to it.
- False alarms: `related` always shows 20 or 30 rules if there are as many, also for a draft that fits none.
- How it works for other projects and languages. The rules are in English, made up and use common terms that an agent easily
  guesses. The drafts with other words avoid the words of the rules on purpose.
