# Agent Guide

`reqmd` is a command line tool in Rust that manages the requirements of a project as Markdown, one file per requirement.
It is built for coding agents and helps them find related rules before they write a new one. Why it exists and which
tools were rejected: `backlog decision list`. The file format: TASK-1.

- **Commit and push to `origin` without asking.** This replaces the rule never to push on your own. Never force-push,
  amend pushed commits or hard-reset.
- **Install only what passed:** `reqmd` is used by other projects on this machine, so a version is installed there only
  after all tests are green.
- **`reqmd` knows no project that uses it.** No name, requirement or special case of one goes into code, tests, docs,
  tasks or commits; examples are made up.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 2.0.0 -->
<h2>Backlog.md</h2>
<p>This project uses Backlog.md for tasks (plans, acceptance criteria, Q&amp;A), drafts, milestones, docs and project decisions.</p>
<ul>
<li><code>backlog agent-instructions</code> — Start here for Backlog work.</li>
<li><code>backlog &lt;command&gt; --help</code> — Commands and options (record changes via CLI only).</li>
</ul>
<!-- BACKLOG.MD GUIDELINES END -->
