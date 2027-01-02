# File format

`reqmd` keeps the requirements of a project as Markdown files, one per requirement. This page describes version `v1` of
the format, with a made-up library as example.

```
.reqmd/
  config.yaml
  fr/
    FR-LOAN-03.md
    FR-LOAN-12.md
```

## IDs

The file name is the ID, for example `FR-LOAN-12`: the kind, the domain and a number. The ID is not repeated in the file.

- IDs are written in upper case, the folder is the kind in lower case.
- The number counts per kind and domain and has at least two digits. `FR-LOAN-1` and `FR-LOAN-01` are the same ID.
- An ID is fixed once it is on the main branch. If two branches took the same number, the one merged later gets a new one.
- Every file lies directly in the folder of its kind.
- Files are never deleted, so no number is given twice. A rule that no longer holds changes its `state` instead.

## Configuration

```yaml
schema: v1
kinds:
  fr: What the system does
  nfr: How well the system does it
domains:
  loan: Borrowing, extending and returning books
  user: Readers and their accounts
tags:
  fair-access: Every reader gets a fair chance to borrow a book
```

All keys are in lower case. Kinds and domains consist of letters and digits, tags may also contain hyphens. The sentence
behind a kind, domain or tag is required and says what belongs there. It can only name rules that are `planned`, `active` or
`retiring`.

| Entry | Purpose | Required |
| --- | --- | --- |
| `schema` | Version of the file format. A `reqmd` that does not know it refuses to work on the files. | yes |
| `kinds` | Allowed first parts of an ID | yes |
| `domains` | Allowed middle parts of an ID | yes |
| `tags` | Allowed tags | no |
| `references` | Files and folders outside of `.reqmd` in which IDs are checked | no |

### References

Tests and code can name rules by their ID. `reqmd check` searches the paths listed in `references`, which are relative to the
folder that holds `.reqmd`:

```yaml
references: [src, tests]
```

- It reports IDs that do not exist, IDs without the hyphen before the number, and rules that are `replaced`, `retired` or
  `discarded`. Only names with a kind from `kinds` count as an ID, so `AES-GCM-256` is fine.
- IDs are found only as they are written in the files of the rules, not as `fr_loan_12`.
- List only what is always kept up to date. A folder with finished tasks may rightly name old rules, which would be reported.
- Files and folders below a listed path are skipped if their name starts with a dot, and so are binary files and symbolic links.
- If two branches took the same number and one rule gets a new one, the old ID belongs to the other rule. A test that still
  names it is wrong, but cannot be noticed. Search for the old ID by hand when you give a rule a new number.

## Requirement

```markdown
---
title: A reserved book cannot be extended
state: active
rationale: Readers who wait for a book should not be blocked forever.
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
```

### Fields

| Field | Purpose | Required |
| --- | --- | --- |
| `title` | The rule in one short sentence. It says what holds, not only the topic. | yes |
| `state` | Whether the rule holds, does not hold yet or no longer holds | yes |
| `tags` | Topics that cut across domains, only those listed in `config.yaml` | no |
| `relations` | Links to other rules | no |
| `rationale` | Why the rule exists, for example the law or contract it comes from or why an exception was granted | no |
| `reason` | Why the rule no longer holds or will be dropped | for `retiring`, `replaced`, `retired` and `discarded`; not allowed otherwise |
| `replaces` | IDs of the rules this one takes the place of | only for a successor |

Put a value in quotes if it contains `: ` or ` #`. Without quotes, YAML rejects the first and silently drops everything
after the second. As a comment cannot be told from text cut off by accident, comments are not allowed in the fields.

`rationale` and `reason` are two different things: the first says why a rule was made and stays in the file when the rule no longer
holds, the second says why it ended. `reqmd related` shows the `rationale`, but does not search in it.

Leave `rationale` out if there is nothing to say, as an empty one is reported.

### States

| State | Meaning |
| --- | --- |
| `planned` | decided, but not built yet |
| `active` | built and in force |
| `retiring` | still in force, but will be dropped without a successor |
| `replaced` | a newer rule took its place |
| `retired` | was in force and was dropped without a successor |
| `discarded` | was planned and never built |

The files hold no dates, Git knows when a state changed.

### Relations

| Relation | Meaning |
| --- | --- |
| `exception_to` | This rule is an intended exception to the other one. |
| `uses` | This rule builds on the other one, for example on a term it defines. |

If a rule uses another one or is an exception to it, only its own file says so. `reqmd show` prints the relation for both. Two
rules may use each other if each of them really builds on the other. Exceptions must not run in a circle, not even over
several rules, as no rule would be left that the others are an exception to.

A rule that is `planned`, `active` or `retiring` can only refer to
rules in one of these three states; one that no longer holds keeps its relations as they are. No rule refers to or replaces itself.

### Text

The text up to the first heading is the rule. It is required.

Scenarios are optional examples of the rule. Each starts with `## Scenario: <title>`, no other headings are allowed. Below
it come only these steps, each written like `- **Given** Ben has borrowed a book`:

1. `**Given**`, `**When**` and `**Then**`, exactly once each and in this order
2. `**And**` after any of them, as often as needed

A long step may continue on the next line, indented by two spaces.

The title, the `rationale` and the text can name other rules by their ID. As with relations, a rule that is `planned`, `active` or `retiring` can
only name rules in one of these three states. The rules in its `replaces` are an exception, so it can explain what it replaces.
An ID without the hyphen before the number, such as `FR-LOAN12`, is reported, also in the sentences of `config.yaml`.

## Replacing a rule

When the meaning of a rule changes, a new rule takes its place and names the old one:

```yaml
title: A loan lasts four weeks
state: planned
replaces: [FR-LOAN-05]
```

- The old rule stays `active` until the new one is built and `active`. Then it becomes `replaced`.
- A rule that is `retiring` cannot have a successor. It goes back to `active` before a new rule names it in `replaces`.
- An old rule that is still `planned` becomes `replaced` at once.
- One rule can replace several, and several rules can replace one. When splitting a rule, write all successors before the
  first one is built. The old rule becomes `replaced` when all of them are built.
- Every `replaced` rule is named in `replaces` by at least one other rule.
- Rules that refer to the old one have to be adapted: point them to the new rule or remove the link.

A typo is not a change of meaning and is simply corrected in the file.
