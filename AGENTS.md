# Agent Guide

`reqmd` is a command line tool in Rust that manages the requirements of a project as Markdown, one file per requirement.
It is built for coding agents and helps them find related rules before they write a new one. Why it exists and which
tools were rejected: `backlog decision list`. The file format: `docs/file-format.md`.

- **Commit and push to `origin` without asking.** This replaces the rule never to push on your own. Never force-push,
  amend pushed commits or hard-reset.
- **A pushed `feat` or `fix` is a release:** CI publishes it right after lint and tests, and everyone who installs `latest`
  gets it. The version comes from the commits, `Cargo.toml` stays at `0.0.0-dev`. A breaking change raises the minor version.
- **Install only what passed:** `reqmd` is used by other projects on this machine, so it is installed there only from a
  release, with the script described in `README.md`.
- **`reqmd` knows no project that uses it.** No name, requirement or special case of one goes into code, tests, docs,
  tasks or commits; examples are made up.
- **A changed command changes its descriptions too.** Whoever adds or changes a command adapts `src/agent-instructions.md` and
  `README.md` in the same commit. A test only notices a command that is missing in the instructions.
- **What agents read is measured behaviour:** the output of `related --text`, the block of `reqmd init` and
  `src/agent-instructions.md` decide what agents do and what they cost. Run `make search` after a change to the list, and
  measure with `make measure-agents` before pushing if the wording or the steps change.
- **Measuring agents costs money:** show the user the number of runs and the expected price before starting
  `make measure-agents`, or `run` or `rate` of `tests/agents/measure.py`. Commit the cases and what counts as right before the
  first run.
- **Settle one decision at a time with the user.** Explain it in plain words with a short example, recommend one option and
  end with a single question. No list of open points at once.

## Bugs and issues

GitHub issues are the inbox, Backlog.md is the work plan. An issue says what is wrong, a task says how it gets solved, and
the progress is kept only in the task.

1. Bugs are reported as GitHub issues, with made-up examples like everywhere else.
2. The user decides whether an issue is taken on. If not, it is closed with the reason.
   Reproduce an issue with the latest release before proposing to work on it, and show the user the result.
3. A small fix is made right away, without a task. Anything that needs a plan becomes a task that links the issue:
   `backlog task create "<title>" --type bug --ref <issue URL>`.
4. The commit that solves it says `Fixes #<number>` in its body, so GitHub closes the issue on the push to `main`.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 2.0.0 -->
<h2>Backlog.md</h2>
<p>This project uses Backlog.md for tasks (plans, acceptance criteria, Q&amp;A), drafts, milestones, docs and project decisions.</p>
<ul>
<li><code>backlog agent-instructions</code> — Start here for Backlog work.</li>
<li><code>backlog &lt;command&gt; --help</code> — Commands and options (record changes via CLI only).</li>
</ul>
<!-- BACKLOG.MD GUIDELINES END -->
