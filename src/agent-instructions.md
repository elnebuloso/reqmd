# Working with requirements in reqmd

A requirement is one rule about what the system does (`fr`) or how well it does it (`nfr`). Each rule is one Markdown file
in `.reqmd`, and its file name is its ID, such as `FR-LOAN-12`: the kind, the domain and a number. The examples here
come from a made-up library.

`reqmd` shows you the rules a new one could contradict. Whether it does is for you to judge, and for the user to decide.

## Find rules

- `reqmd related --text "<the new rule>" --search-words "renew, prolong"` prints one line for each of the closest rules in force
  and how to go on.
  **Start with it before you write a rule or change behaviour**, no other search is needed. The search words are described below.
  If you have run it already for this rule, do not run it again.
- `reqmd list` shows all rules in force or planned, `--domain loan`, `--tag <tag>` and `--state retired` narrow it down, and
  `--full` prints them in full.
- `reqmd show FR-LOAN-12` prints a rule with its relations from both sides.
- `reqmd related FR-LOAN-12` prints the rules about the same thing. It also takes a draft: `reqmd related draft.md`.
  `--search-words "renew, prolong"` also finds rules that use these words, as described below.
  Rules in force that name each other, in a relation or in the text, are always shown.

`reqmd browser` shows all rules to the user as a page, with search and filters. It runs until it is stopped, so do not start it
yourself: name the command if the user wants to look at the rules.

If a change of behaviour goes against one, ask the user whether the rule changes too.

## Agree on domains first

`.reqmd/config.yaml` lists the allowed kinds, domains and tags, each with a sentence that says what belongs there:

```yaml
domains:
  loan: Borrowing, extending and returning books
```

If no domain fits the new rule, propose one or a few to the user, each with its sentence. **Wait for the answer before you
change `config.yaml` or write the rule**, as a domain becomes part of every ID and cannot be renamed later. If you cannot ask,
end your work with the proposal. The same holds for a new kind or tag.

## Write a rule

**Most rules** are written with the one command that `reqmd related --text` prints, without any file:

```sh
reqmd add --prefix FR-LOAN --title "A reserved book cannot be extended" \
  --text "A reader MUST NOT extend a loan while someone else has reserved the book." \
  --search-words "renew, prolong" --judged "FR-LOAN-03: <a case and why both hold in it>"
```

Judge the first 3 rules of the list, each with its own `--judged`. `--replaces FR-LOAN-05` names a rule that the new one takes
the place of, `--exception-to FR-LOAN-03` one it is an intended exception to, and `--scenario` adds an example, each step on its
own line:

```sh
  --scenario "Reserved by another reader
Given Ben has borrowed a book
And Anna has reserved it
When Ben extends his loan
Then it is refused"
```

If you find a rule in the list that cannot hold together with the new one, ask the user instead, as described below.

**For a rule with a `rationale`, `tags` or `uses`** write a draft:

1. Write a draft outside of `.reqmd`, such as `draft.md`, in the language of the existing rules:

   ```markdown
   ---
   title: A reserved book cannot be extended
   state: planned
   ---
   A reader MUST NOT extend a loan while someone else has reserved the book.

   ## Scenario: Reserved by another reader
   - **Given** Ben has borrowed a book
   - **And** Anna has reserved it
   - **When** Ben extends his loan
   - **Then** it is refused
   ```

   - `title` says what holds, not only the topic. The text up to the first heading is the rule: one rule per file.
   - `state` is `planned` if the rule is not built yet, and `active` if it is.
   - Scenarios are optional examples. The words `Scenario`, `Given`, `When`, `Then` and `And` stay English, other headings are not
     allowed. A long step may continue on the next line, indented by two spaces.
   - Optional fields: `tags: [fair-access]`, and `relations:` with `exception_to: [FR-LOAN-03]` for an intended exception to
     another rule or `uses: [FR-LOAN-03]` for a rule this one builds on. Write a relation only in the file
     of the rule that uses the other or is the exception. Two rules may use each other if each really builds on the other.
   - `rationale: Readers who wait should not be blocked forever.` is optional too and says in a sentence why the rule exists. It
     helps most for an exception, a threshold or a rule from a law or contract. **Never invent it:** write only what the user or
     a source says, and otherwise leave it out. What the rule demands belongs in the text, not here.
   - The text can name other rules by their ID, but only rules that are `planned`, `active` or `retiring` and those in `replaces`.
   - Put a value in quotes if it contains `: ` or ` #`.
2. The search compares words, so it misses a rule that says the same in other words. Think of 5 to 10 single words that such a
   rule might use and the draft does not: other names for the same people, things and actions, and the opposite action, in the
   language of the rules. Prefer words from `config.yaml`. For the draft above these could be
   `"renew, prolong, borrower, period, hold, waiting"`.
3. Run `reqmd create draft.md --prefix FR-LOAN --search-words "renew, prolong, ..."`. It writes nothing yet, but prints the
   related rules and creates `draft.review.yaml`. The words are only used for the search and do not get into the rule.
4. Read every rule and fill in the list as its first lines explain. The reason names a concrete case and what both rules
   demand in it.
5. Run the same command again, with the same words and `--review draft.review.yaml`. It searches again and writes the rule under
   the next number, unless a judgement forbids it.
6. Delete the draft and the list.

If a rule contradicts the draft, stop and ask the user which of the two holds. **Ask before you write** also if the two fit
only when one of them is read in a certain way, or if the existing rule would have to be adapted. Say which reading you
suggest. Do not write the rule first and mention it afterwards.

For example, a rule says "The desk offers two services: borrowing and returning", and the draft adds reserving. That is
`contradicts`, although the old rule only seems to need an addition. A detail that neither rule mentions is no reason to ask.

Put the answer into the rules, not only into the judgement: word the draft so that only one reading is left, name the rule in
`exception_to`, or change the old rule as described below. Then judge again. Never change a judgement just to get past the
refusal. If a rule says the same already, tell the user and do not write it again.

## Change a rule

- **The meaning stays**, for example a typo: correct the file.
- **The meaning changes:** never rewrite the old rule. Write the new one with `reqmd add --replaces FR-LOAN-05`. If it needs a
  draft, name the old rule in it and run
  `reqmd replace draft.md --prefix FR-LOAN --search-words "..."`, which works like `create`:

  ```yaml
  title: A loan lasts four weeks
  state: planned
  replaces: [FR-LOAN-05]
  ```

  The old rule stays `active` until the new one is built. If it becomes `replaced` right away, the command asks for `--reason`.
- **One rule becomes several:** write all of them with `replace` before the first one is built. Otherwise the old rule is
  `replaced` too early.

## Change the state

| Event | Command |
| --- | --- |
| a planned rule is built | `reqmd activate FR-LOAN-20` |
| a rule no longer holds and has no successor | `reqmd retire FR-LOAN-03 --reason "..."` |
| a rule still holds, but will be dropped without a successor | `reqmd retire FR-LOAN-03 --later --reason "..."` |
| a planned rule will not be built | `reqmd discard FR-LOAN-20 --reason "..."` |

With `--later` the rule becomes `retiring` and holds until `reqmd retire FR-LOAN-03` ends it. If it stays after all, or gets a
successor, set it back first with `reqmd activate FR-LOAN-03`. `reqmd list --state active` leaves out rules that are `retiring`,
`reqmd list` shows them.

Do not edit `state` by hand. The commands name the rules that still refer to one that no longer holds, and
`config.yaml` if it does: adapt those.

**Never delete or rename the file of a rule**, not even of one that no longer holds. `reqmd check` cannot notice it, and a
deleted number could be given twice.

## Check

Run `reqmd check` after every change. It reports everything that violates the format. If `references` in `config.yaml` lists
files or folders, such as `references: [tests]`, it also reports IDs there that do not exist or whose rule no longer holds.
Do not just swap the ID: read the new rule and adapt the test or code to it. If a rule got a new number because two branches
took the same one, search for the old ID yourself, as it now belongs to the other rule and is not reported.

`reqmd init` sets up a project and brings
the block in `AGENTS.md` up to date.
