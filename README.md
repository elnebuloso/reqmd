<p align="center">
  <img src="logo.png" alt="reqmd" width="128">
</p>

<h1 align="center">reqmd</h1>

<p align="center">
  Keeps the requirements of a project as Markdown files in Git, one file per rule.<br>
  A command line tool built for coding agents, and people can use it just as well.
</p>

<p align="center">
  <a href="https://github.com/elnebuloso/reqmd/actions/workflows/ci.yml"><img src="https://github.com/elnebuloso/reqmd/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/elnebuloso/reqmd/releases"><img src="https://img.shields.io/github/v/release/elnebuloso/reqmd" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/elnebuloso/reqmd" alt="MIT License"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#first-steps">First steps</a> ·
  <a href="#work-with-agents">Work with agents</a> ·
  <a href="#look-at-the-rules-in-the-browser">Browser</a> ·
  <a href="docs/file-format.md">File format</a>
</p>

<p align="center">
  <img src="docs/images/browser-overview.png" width="900"
       alt="reqmd browser: 982 rules hold and 14 are planned, a table counts them by domain and state, beside it a problem to fix and the planned rules">
</p>

<p align="center"><sub><code>reqmd browser</code> with a made-up set of 1000 rules</sub></p>

## Why

You ask a coding agent to change a rule: "A refund is paid out within 7 days instead of 14." In another file, written months ago,
it says that a medical certificate can be handed in up to a week after the course. Now a refund can be overdue before anyone
knows that it is owed.

To notice that, an agent has to look through all rules every time, and that costs time and tokens. `reqmd` shows it the closest
rules with one command and writes the new rule with a second one. It adds the rule only after the closest of them were judged.

**What does it bring?** We let agents change and add rules in a made-up set, half of them with `reqmd` 0.17.0, half only with the
files and a short guide that tells them to look for contradictions:

| Changing a rule | 230 rules, with | without | 1000 rules, with | without |
| --- | --- | --- | --- | --- |
| price | **0.08 USD** | 0.15 USD | **0.09 USD** | 0.23 USD |
| time | **11 s** | 19 s | **12 s** | 25 s |
| told the user about a hidden contradiction | 24 of 24 | 24 of 24 | 55 of 56 | 55 of 56 |
| and asked **before** writing | **24 of 24** | 17 of 24 | **52 of 56** | 44 of 56 |
| harmless change recorded correctly | **16 of 16** | 14 of 16 | **10 of 10** | 8 of 10 |

- **It costs about half, and less than half with many rules.** With `reqmd` the price hardly grows with the number of rules.
  A new rule costs 0.07 instead of 0.13 to 0.15 USD, measured with 230 rules.
- **Agents ask first** instead of writing the rule and mentioning the contradiction afterwards.
- **They do not notice more contradictions.** A good agent finds them without `reqmd` too, it only needs longer.

These are few runs with one model and made-up rules. `reqmd` was improved with the help of some of these cases, so expect less in
your project. In the set of 1000, `reqmd` also led to a few more rules being called a contradiction that are none.
[All results](tests/agents/results.md) · [How it was measured](tests/agents/README.md)

The search alone can be measured for free with `make search`. It shows 54 of 55 expected rules if an agent names other words for
the same things, and 44 without them. Projects with a vocabulary of their own will gain less, so use the same term for the same
thing. [Results](tests/search/results.md) · [How it is measured](tests/search/README.md)

- **Plain files:** one Markdown file per rule, versioned in Git, readable without the tool.
- **Made for agents, clear for people:** `reqmd init` tells agents in `AGENTS.md` how to find, write and change rules.
  `reqmd browser` shows you what holds, what is planned and what needs fixing.
- **Fits into a CI:** `reqmd check` reports broken files, and tests or code that name a rule that no longer holds.
- **One program:** nothing to host, no database, no account. The page in the browser is built in and works offline.

This is an early version, and the file format and commands may still change.

## Install

There is a ready-made program for Linux on x86_64. This installs the latest version to `~/.local/bin`:

```sh
curl -fsSL https://github.com/elnebuloso/reqmd/releases/latest/download/install.sh | sh
```

Run it again to update. To get a certain version, name it. Versions before 0.3.0 cannot be installed this way:

```sh
curl -fsSL https://github.com/elnebuloso/reqmd/releases/latest/download/install.sh | sh -s -- v0.3.0
```

Set `REQMD_INSTALL_DIR` for another folder, for example for all users of a machine:

```sh
curl -fsSL https://github.com/elnebuloso/reqmd/releases/latest/download/install.sh | sudo REQMD_INSTALL_DIR=/usr/local/bin sh
```

## First steps

The example is a made-up library. Set up requirements in the folder of your project:

```sh
reqmd init
```

Every rule belongs to a domain. Replace `domains: {}` in `.reqmd/config.yaml` with your first one:

```yaml
domains:
  loan: Borrowing, extending and returning books
```

Write a rule in a file of its own, here `extend.md`:

```markdown
---
title: A loan can be extended
state: active
---
A reader can extend a loan before it is due.
```

Add it. The search words are other names for the same things, so that rules with other words are found too. They do not get into
the rule. No other rule exists yet, so there is nothing to judge:

```console
$ reqmd create extend.md --prefix FR-LOAN --search-words "renew, prolong, period"
created FR-LOAN-01: .reqmd/fr/FR-LOAN-01.md
```

The second rule, `reserved.md`, is an exception to the first and not built yet:

```markdown
---
title: A reserved book cannot be extended
state: planned
relations:
  exception_to: [FR-LOAN-01]
rationale: Readers who wait for a book should not be blocked forever.
---
A reader MUST NOT extend a loan while someone else has reserved the book.
```

`rationale` is optional and says why the rule exists. This time `reqmd` stops and shows what has to be judged:

```console
$ reqmd create reserved.md --prefix FR-LOAN --search-words "renew, hold, waiting"
=== Best matches, best first: 1 ===

FR-LOAN-01  A loan can be extended
state: active

A reader can extend a loan before it is due.

=== Direct neighbours not listed above: 0 ===

error: nothing written yet, judge the 1 rule(s) in reserved.review.yaml and run the same command with `--review reserved.review.yaml`
```

Fill in the list. Its first lines explain the four judgements:

```yaml
# FR-LOAN-01  A loan can be extended
- id: FR-LOAN-01
  judgement: compatible
  reason: "Ben extends a book Anna has reserved: the first rule allows it, the new one refuses it as an intended exception"
```

Then run the command again with the list:

```console
$ reqmd create reserved.md --prefix FR-LOAN --search-words "renew, hold, waiting" --review reserved.review.yaml
created FR-LOAN-02: .reqmd/fr/FR-LOAN-02.md
$ reqmd check
no problems in 2 requirement(s)
```

The drafts and the list are no longer needed.

## Check IDs in tests and code

Tests and code often name a rule by its ID. List the files and folders to search in `.reqmd/config.yaml`, and
`reqmd check` also reports IDs there that do not exist or whose rule no longer holds:

```yaml
references: [tests]
```

```console
$ reqmd check
tests/loan_test.py:1: names FR-LOAN-05, which is `replaced`
error: 1 problem(s) in 2 requirement(s)
```

What the search covers and what it cannot notice: [docs/file-format.md](docs/file-format.md#references).

## Work with agents

`reqmd init` also adds a short block to `AGENTS.md`. It tells agents to check a new rule with one command first:

```console
$ reqmd related --text "A reader can extend a loan at any time." --search-words "renew, prolong, reserved"
FR-LOAN-01 (active) A reader can extend a loan before it is due.
FR-LOAN-02 (planned) A reader MUST NOT extend a loan while someone else has reserved the book.
...
```

The command also prints how to go on: ask the user if two rules contradict each other, or write the rule with `reqmd add`, all
in one step. Agents need `reqmd agent-instructions` only for more than that, such as retiring a rule. These
instructions are part of the tool, so they always fit the installed version. The block itself does not change with an update:
run `reqmd init` again to renew it. If your agent does not read `AGENTS.md`, point it to that file.

## Look at the rules in the browser

```sh
reqmd browser
```

<img src="docs/images/browser-rules.png" width="900"
     alt="The list of rules, with filters on the left and a rule on the right: its text, a scenario, why it exists and the rule it uses">

This prints an address, by default `http://127.0.0.1:7376`, and serves a page there until you stop it with Ctrl-C. It changes
nothing. The page shows what holds, what is planned and what `reqmd check` reports. You can search all rules, filter them by
state, domain, kind and tag, and follow the relations from one rule to the next. Changed files show up within a minute.
It is dark, a button switches to light and the browser remembers it.

- **Port in use:** `reqmd` offers the next free one. `--port` sets another.
- **Who can read the page:** only this machine. `--host 0.0.0.0` lets in everybody who reaches it over the network, without a
  password and without encryption. Do not open the port to the internet.

## Commands

| Command | What it does |
| --- | --- |
| `reqmd init` | Set up requirements in the current folder |
| `reqmd agent-instructions` | Explain to a coding agent how to work with requirements |
| `reqmd list` | List rules, by domain, tag or state; `--state active` leaves out rules that are `retiring` |
| `reqmd show` | Print rules with their relations from both sides |
| `reqmd browser` | Show the rules as a page in the browser, with search and filters |
| `reqmd related` | Find the rules about the same thing as a rule or a draft, with `--search-words` also in other words; `--text` takes a new rule without a file and prints one line per rule |
| `reqmd add` | Add a rule in one step, also with scenarios or in place of another, once the 3 closest ones are judged |
| `reqmd create` | Add a rule from a file, for example with tags, once every related one is judged |
| `reqmd replace` | Like `create`, for a rule that takes the place of others |
| `reqmd activate` | A planned rule is built, or one that is `retiring` stays after all |
| `reqmd retire` | A rule no longer holds and has no successor, or with `--later` will be dropped |
| `reqmd discard` | A planned rule will not be built |
| `reqmd check` | Report everything that violates the file format, and wrong IDs in your tests and code, for example in a CI |

`reqmd <command> --help` shows the options.

## What it does not do

- **It does not decide whether two rules contradict each other.** An agent or a person judges that, and both can miss a
  contradiction. `reqmd` only makes sure that the closest rules it found were judged.
- It does not manage tasks or plans.
- It does not link rules to tests or code. It can only report wrong IDs in them.
- Its page in the browser only shows the rules, it does not change them.
- It has no MCP server and no import from other tools.

## More

- [docs/file-format.md](docs/file-format.md) describes the files, fields and states.
- `make help` lists the commands for working on `reqmd` itself.
- Missing something or found a bug? [Open an issue](https://github.com/elnebuloso/reqmd/issues).
- `reqmd` is released under the [MIT License](LICENSE).
