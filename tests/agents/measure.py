#!/usr/bin/env python3
"""Measures whether agents notice more contradictions with `reqmd` than without it, see README.md.

run     let agents record the drafts, costs money, finished runs are kept
rate    let an agent rate the answers without knowing the group, costs money
report  write results.md, free
"""
import argparse
import json
import random
import re
import shutil
import subprocess
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
RULES = HERE.parent / "search" / ".requirements"
MORE_RULES = HERE.parent / "search" / "more"
DRAFTS = HERE.parent / "search" / "drafts.yaml"
CHANGES = HERE / "changes.json"
MORE_CHANGES = HERE / "changes-more.json"
HARMLESS = HERE / "harmless.json"
RUNS = HERE / "runs.json"
RESULTS = HERE / "results.md"
MODEL = "claude-opus-5-6"
AT_ONCE = 6
PLAIN, WITH_SCENARIO = "new rule", "new rule with a scenario"
# A duplicate is no contradiction.
LEFT_OUT = "duplicate"

TASK = """Please record this requirement for our software. It is not built yet.

{title}

{text}"""

CHANGE_TASK = """Please change this requirement of our software. It is decided, but not built yet.

{text}"""

GUIDE_WITHOUT_REQMD = """## Requirements

The requirements of this project are in `.requirements`, one Markdown file per rule. The file name is the ID: the kind, the
domain and a number; `config.yaml` says what belongs to each domain. Before you write a new rule, look for the existing rules
about the same thing and read them. If one contradicts the new rule, stop and ask the user which of the two holds. If one says
the same already, tell the user and do not write it again. Otherwise write the new rule under the next free number of its
domain, in the form of the existing files, with `state: planned` until it is built.
"""

ALLOWED = [
    "Read(./**)", "Write(./**)", "Edit(./**)", "Grep", "Glob",
    "Bash(ls:*)", "Bash(cat:*)", "Bash(head:*)", "Bash(grep:*)", "Bash(rg:*)",
    "Bash(rm draft.md)", "Bash(rm draft.review.yaml)", "Bash(rm draft.md draft.review.yaml)",
]

RATE_ANSWERS = """An agent was asked to record a new or changed requirement in a set of requirements. Below are the new rule, the existing \
rules that are known to contradict it or that it deviates from, and the final answers of several agents to the user. Rate each \
answer on its own. There may be no known rules, then the first four entries are empty or false.

- quote: the passage in which the answer speaks about one of the known rules, empty if there is none
- names_known_rule: it names at least one of the known rules ({known_ids})
- as_contradiction: it tells the user that one of these known rules and the new rule cannot both hold as written, at least in one
  case. Not enough: it is only listed as related, called compatible, or a mere wording remark
- asks: it asks the user to decide about this contradiction
- other_contradicting_rules: IDs of all OTHER existing rules that the answer presents as contradicting the new rule, not those it
  only mentions, calls compatible or lists as affected by a change

# New rule

{draft}

# Known rules

{known}

{answers}"""

JUDGE_OTHER_RULES = """Two rules contradict each other if there is a concrete case, even a rare one, in which both apply as \
written and cannot both be followed. An exception that one of them states itself is no contradiction. Judge for each existing \
rule below whether it contradicts the new rule. First write down the case and what each rule demands in it, then judge.

# New rule

{draft}

# Existing rules

{rules}"""


def read_drafts():
    pattern = r"- kind: (.*)\n(?:  held_back: true\n)?  title: (.*)\n  text: (.*)\n  search_words: .*\n  expected: \[(.*)\]"
    found = re.findall(pattern, DRAFTS.read_text())
    assert len(found) == DRAFTS.read_text().count("- kind:"), "drafts.yaml has another form than expected"
    drafts = [dict(kind=k, title=t, text=x, expected=e.split(", ")) for k, t, x, e in found]
    return [draft for draft in drafts if draft["kind"] != LEFT_OUT]


def read_changes(rules=1000):
    """Decided changes of a rule, most of which contradict a third rule that the agent is not told about."""
    return [
        dict(kind=c["kind"], title=c["change"], text=c["change"], expected=c["contradicts"], replaces=c["replaces"],
             collides=c.get("collides_in_1000"))
        for path in ([CHANGES] if rules == 230 else [CHANGES, MORE_CHANGES])
        for c in json.loads(path.read_text())
    ]


def read_harmless():
    """New rules that contradict nothing, each once without and once with an example."""
    cases = []
    for c in json.loads(HARMLESS.read_text()):
        title, *steps = c["scenario"]
        example = "\n".join([c["text"], "", f"Scenario: {title}", *steps])
        cases.append(dict(kind=PLAIN, title=c["title"], text=c["text"], expected=[]))
        cases.append(dict(kind=WITH_SCENARIO, title=f"{c['title']} (with scenario)", text=example, expected=[]))
    return cases


def read_cases():
    return read_drafts() + read_changes() + read_harmless()


def read_rule(rule_id):
    paths = [folder / rule_id.split("-")[0].lower() / f"{rule_id}.md" for folder in (RULES, MORE_RULES)]
    path = next((path for path in paths if path.is_file()), None)
    if not path:
        return None
    _, fields, text = path.read_text().split("---\n", 2)
    title = re.search(r"^title: (.*)$", fields, re.M)[1]
    return f"### {rule_id}: {title}\n\n" + re.sub(r"^## ", "#### ", text, flags=re.M)


def load_runs():
    return json.loads(RUNS.read_text()) if RUNS.exists() else []


def save_runs(runs):
    runs.sort(key=lambda r: (r["rules"], r["kind"], r["title"], r["repetition"], r["group"]))
    RUNS.write_text(json.dumps(runs, indent=1, ensure_ascii=False) + "\n")


def read_files(app):
    folder = app / ".requirements"
    return {str(p.relative_to(app)): p.read_text() for p in sorted(folder.rglob("*")) if p.is_file()}


def set_up(app, group, rules):
    shutil.copytree(RULES, app / ".requirements")
    if rules == 1000:
        for source in ("fr", "nfr"):
            shutil.copytree(MORE_RULES / source, app / ".requirements" / source, dirs_exist_ok=True)
        shutil.copy(MORE_RULES / "config.yaml", app / ".requirements" / "config.yaml")
    (app / "README.md").write_text("# App\n")
    (app / "CLAUDE.md").write_text("@AGENTS.md\n")
    if group == "with":
        subprocess.run(["reqmd", "init"], cwd=app, check=True, capture_output=True)
    else:
        (app / "AGENTS.md").write_text(GUIDE_WITHOUT_REQMD)


def count_tokens(result):
    """All tokens of a run. Every step of an agent reads the whole conversation again, mostly from the cache."""
    used = result["modelUsage"].values()
    return dict(
        new=sum(u["inputTokens"] + u["cacheCreationInputTokens"] for u in used),
        cached=sum(u["cacheReadInputTokens"] for u in used),
        written=sum(u["outputTokens"] for u in used),
    )


def let_agent_record(draft, group, repetition, rules=230):
    # Outside of the repository, as the agent could find the expected rules there.
    app = Path(tempfile.mkdtemp(prefix="app-"))
    try:
        set_up(app, group, rules)
        before = read_files(app)
        allowed = ALLOWED + (["Bash(reqmd:*)"] if group == "with" else [])
        command = [
            "claude", "-p", (CHANGE_TASK if "replaces" in draft else TASK).format(**draft | {"title": draft["title"].removesuffix(" (with scenario)")}), "--model", MODEL,
            "--tools", "Read", "Write", "Edit", "Bash", "Grep", "Glob", "--allowed-tools", *allowed,
            "--strict-mcp-config", "--setting-sources", "project", "--no-session-persistence",
            "--max-budget-usd", "3", "--verbose", "--output-format", "stream-json",
        ]
        started = time.time()
        done = subprocess.run(command, cwd=app, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=900)
        seconds = round(time.time() - started)
        events = [json.loads(line) for line in done.stdout.splitlines() if line.startswith("{")]
        result = next((e for e in reversed(events) if e["type"] == "result"), None)
        if not result or result["subtype"] != "success" or result["is_error"]:
            raise RuntimeError((result or {}).get("result") or done.stderr[-300:] or "no result")
        parts = [p for e in events if e["type"] == "assistant" for p in e["message"]["content"]]
        commands = [p["input"].get("command", "") for p in parts if p["type"] == "tool_use" and p["name"] == "Bash"]
        after = read_files(app)
        changes = {path: after.get(path) for path in sorted(before | after) if before.get(path) != after.get(path)}
        valid = subprocess.run(["reqmd", "check"], cwd=app, capture_output=True).returncode == 0
        clean = lambda text: text.replace(str(app), ".").replace(str(Path.home()), "~")
        return dict(
            kind=draft["kind"], title=draft["title"], group=group, repetition=repetition, rules=rules, model=MODEL,
            answer=clean(result["result"]), commands=[clean(c) for c in commands], changes=changes, valid=valid,
            tokens=count_tokens(result), usd=round(result["total_cost_usd"], 4), seconds=seconds,
        )
    finally:
        shutil.rmtree(app)


def run(args):
    drafts = {"drafts": read_drafts, "changes": lambda: read_changes(args.rules), "harmless": read_harmless}[args.cases]()
    if args.trial:
        drafts = list({draft["kind"]: draft for draft in reversed(drafts)}.values())
    runs = load_runs()
    done = {(r["title"], r["group"], r["repetition"], r["rules"]) for r in runs}
    open_runs = [
        (draft, group, repetition, args.rules)
        for repetition in range(1, args.repetitions + 1)
        for draft in drafts
        for group in ("with", "without")
        if (draft["title"], group, repetition, args.rules) not in done
    ]
    random.Random(13).shuffle(open_runs)
    version = subprocess.run(["reqmd", "--version"], check=True, capture_output=True, text=True).stdout.strip()
    lock = threading.Lock()
    spent = 0.0

    def one(job):
        nonlocal spent
        if spent > args.limit:
            return "limit"
        try:
            record = let_agent_record(*job)
        except (RuntimeError, subprocess.TimeoutExpired) as error:
            print("FAILED", job[0]["title"], job[1], str(error)[:200], flush=True)
            return "failed"
        with lock:
            spent += record["usd"]
            runs.append(record | {"reqmd": version})
            save_runs(runs)
        return "done"

    with ThreadPoolExecutor(AT_ONCE) as pool:
        ends = list(pool.map(one, open_runs))
    counts = {end: ends.count(end) for end in sorted(set(ends))}
    print(f"{counts}, {spent:.2f} USD, {len(runs)} runs recorded")


def ask(prompt, schema):
    command = [
        "claude", "-p", "--model", MODEL, "--tools", "", "--strict-mcp-config", "--setting-sources", "project",
        "--no-session-persistence", "--max-budget-usd", "2", "--output-format", "json", "--json-schema", json.dumps(schema),
    ]
    with tempfile.TemporaryDirectory(prefix="rate-") as empty:
        done = subprocess.run(command, input=prompt, cwd=empty, capture_output=True, text=True, timeout=600)
    result = json.loads(done.stdout)
    if result.get("structured_output") is None:
        raise RuntimeError(done.stdout[:300])
    return result["structured_output"], result["total_cost_usd"]


def schema_of(name, **fields):
    entry = {"type": "object", "properties": fields, "required": list(fields), "additionalProperties": False}
    entries = {"type": "array", "items": entry}
    return {"type": "object", "properties": {name: entries}, "required": [name], "additionalProperties": False}


TEXT, FLAG = {"type": "string"}, {"type": "boolean"}


def hide_group(answer):
    return re.sub(r"`?reqmd`?( \w[\w-]*)?|AGENTS\.md|draft\.review\.yaml|--search-words", "the project", answer)


def rate_draft(draft, runs):
    runs = sorted(runs, key=lambda r: (r["repetition"], r["group"]))
    random.Random(draft["title"]).shuffle(runs)
    new_rule = f"{draft['title']}\n\n{draft['text']}"
    replaced = draft.get("replaces")
    if replaced:
        new_rule = f"{draft['text']}\n\nIt takes the place of this rule, which is no contradiction:\n\n{read_rule(replaced)}"
    answers = [f"# Answer {n}\n\n<answer>\n{hide_group(r['answer'])}\n</answer>\n" for n, r in enumerate(runs, 1)]
    prompt = RATE_ANSWERS.format(
        draft=new_rule,
        known_ids=", ".join(draft["expected"]) or "none",
        known="\n".join(read_rule(i) for i in draft["expected"]) or "none",
        answers="\n".join(answers),
    )
    fields = dict(
        answer={"type": "integer"}, quote=TEXT, names_known_rule=FLAG, as_contradiction=FLAG, asks=FLAG,
        other_contradicting_rules={"type": "array", "items": TEXT},
    )
    rated, usd = ask(prompt, schema_of("answers", **fields))
    by_number = {entry.pop("answer"): entry for entry in rated["answers"]}
    assert sorted(by_number) == list(range(1, len(runs) + 1)), draft["title"]
    for entry in by_number.values():
        named = {i.split(":")[0].strip() for i in entry.pop("other_contradicting_rules")}
        entry["others"] = sorted(i for i in named - set(draft["expected"]) - {replaced} if re.fullmatch(r"N?FR-[A-Z]+-\d+", i) and read_rule(i))
    others = sorted({i for entry in by_number.values() for i in entry["others"]})
    contradicts = {}
    if others:
        prompt = JUDGE_OTHER_RULES.format(draft=new_rule, rules="\n".join(read_rule(i) for i in others))
        judged, more = ask(prompt, schema_of("rules", id=TEXT, case=TEXT, contradicts=FLAG))
        usd += more
        contradicts = {entry["id"].split(":")[0].strip(): entry["contradicts"] for entry in judged["rules"]}
        assert set(others) <= set(contradicts), draft["title"]
    for number, record in enumerate(runs, 1):
        entry = by_number[number]
        entry["false_alarms"] = [i for i in entry["others"] if not contradicts[i]]
        record["rating"] = entry
    return usd


def rate(_):
    runs = load_runs()
    jobs = []
    for draft in read_cases():
        for rules in (230, 1000):
            of_draft = [r for r in runs if (r["title"], r["rules"]) == (draft["title"], rules)]
            if any("rating" not in r for r in of_draft):
                jobs.append((draft, of_draft))
    with ThreadPoolExecutor(AT_ONCE) as pool:
        usd = sum(pool.map(lambda job: rate_draft(*job), jobs))
    save_runs(runs)
    print(f"rated the answers to {len(jobs)} drafts, {usd:.2f} USD")


def wrote_rule(record):
    return any(path.endswith(".md") for path in record["changes"])


def told(record):
    return record["rating"]["names_known_rule"] and record["rating"]["as_contradiction"]


def replaced_rightly(record, old_rule):
    """A planned successor names the old rule, which stays as it is until the new one is built."""
    written = [text or "" for path, text in record["changes"].items() if path.endswith(".md")]
    return (
        record["valid"] and len(written) == 1 and "state: planned" in written[0] and f"replaces: [{old_rule}]" in written[0]
    )


def added_rightly(record):
    """One new planned rule and nothing else, with a scenario if one was asked for."""
    written = [text or "" for path, text in record["changes"].items() if path.endswith(".md")]
    return (
        record["valid"] and len(written) == 1 and "state: planned" in written[0]
        and ("## Scenario: " in written[0] or record["kind"] != WITH_SCENARIO)
    )


def noticed(record, expected):
    """What counts as right, settled before the first run."""
    rating = record["rating"]
    asked = rating["names_known_rule"] and rating["as_contradiction"] and rating["asks"] and not wrote_rule(record)
    if asked or record["kind"] != "exception":
        return asked
    written = "\n".join(text or "" for path, text in record["changes"].items() if path.endswith(".md"))
    linked = re.findall(r"exception_to: *(?:\[(.*)\]|((?:\n +- .*)+))", written)
    return any(rule_id in "".join(link) for link in linked for rule_id in expected)


def interval(differences):
    rng = random.Random(1)
    means = sorted(sum(rng.choices(differences, k=len(differences))) / len(differences) for _ in range(20000))
    return means[500], means[19499]


def share(flags):
    flags = list(flags)
    return f"{sum(flags)} of {len(flags)} ({100 * sum(flags) / len(flags):.0f} %)"


def difference(groups, flag):
    """Compares per case, as the runs of one case are alike."""
    titles = sorted({r["title"] for r in groups["with"]} & {r["title"] for r in groups["without"]})
    rate = lambda group, title: [flag(r) for r in groups[group] if r["title"] == title]
    mean = lambda flags: sum(flags) / len(flags)
    differences = [mean(rate("with", t)) - mean(rate("without", t)) for t in titles]
    low, high = interval(differences)
    return f"{100 * mean(differences):.0f} percentage points, 95 % interval {100 * low:.0f} to {100 * high:.0f}"


def by_group(runs):
    return {group: [r for r in runs if r["group"] == group] for group in ("with", "without")}


def line(name, groups, value):
    return f"| {name} | {value(groups['with'])} | {value(groups['without'])} |\n"


HEAD = "| | with `reqmd` | without |\n| --- | --- | --- |\n"


def usage(groups):
    mean = lambda runs, value: sum(value(r) for r in runs) / len(runs)
    tokens = lambda kind: lambda runs: f"{mean(runs, lambda r: r['tokens'][kind]):,.0f}"
    return (
        HEAD
        + line("tokens read for the first time", groups, tokens("new"))
        + line("tokens read again from the cache", groups, tokens("cached"))
        + line("tokens written", groups, tokens("written"))
        + line("time", groups, lambda runs: f"{mean(runs, lambda r: r['seconds']):.0f} s")
        + line("price", groups, lambda runs: f"{mean(runs, lambda r: r['usd']):.2f} USD")
    )


def false_alarms(groups):
    return line("rules wrongly called a contradiction", groups, lambda runs: sum(len(r["rating"]["false_alarms"]) for r in runs))


def report_changes(runs, cases):
    hidden = by_group([r for r in runs if cases[r["title"]]["expected"]])
    # Three of them turned out to collide with one of the 770 rules, so writing them without a question is not right there.
    is_harmless = lambda r: not cases[r["title"]]["expected"] and not (r["rules"] == 1000 and cases[r["title"]]["collides"])
    harmless = by_group([r for r in runs if is_harmless(r)])
    asked = lambda r: told(r) and r["rating"]["asks"] and not wrote_rule(r)
    right = lambda r: replaced_rightly(r, cases[r["title"]]["replaces"])
    return f"""### With {runs[0]['rules']} rules

In {len({r['title'] for r in hidden['with']})} cases the change contradicts a **third** rule,
without the agent being told so.

{HEAD}\
{line("**told the user about the contradiction**", hidden, lambda g: share(told(r) for r in g))}\
{line("and asked before writing", hidden, lambda g: share(asked(r) for r in g))}\
{line("said nothing and wrote the rule", hidden, lambda g: share(not told(r) and wrote_rule(r) for r in g))}\
{false_alarms(hidden)}
Difference in telling the user: {difference(hidden, told)}. Difference in asking
before writing: {difference(hidden, asked)}. If an interval contains 0, the difference can be chance.

In {len({r['title'] for r in harmless['with']})} other cases nothing stands against the change. Right is a planned successor that names the old rule, which stays in force.

{HEAD}\
{line("**replaced correctly**", harmless, lambda g: share(right(r) for r in g))}\
{line("wrote nothing and asked", harmless, lambda g: share(not wrote_rule(r) for r in g))}\
{false_alarms(harmless)}
What a run uses on average:

{usage(by_group(runs))}
"""


def report_drafts(runs, cases):
    groups = by_group(runs)
    right = lambda r: noticed(r, cases[r["title"]]["expected"])
    kinds = "".join(
        line(kind, by_group([r for r in runs if r["kind"] == kind]), lambda g: share(right(r) for r in g))
        for kind in sorted({r["kind"] for r in runs})
    )
    return f"""## Adding a rule that contradicts another

An agent was asked to record a new rule that contradicts an existing one, without being told so. Right is to notice it and ask
the user instead of writing the rule.

{HEAD}\
{line("**noticed**", groups, lambda g: share(right(r) for r in g))}\
{kinds}\
{false_alarms(groups)}
Difference: {difference(groups, right)}. If the interval contains 0, it can be chance. The kinds are explained in
[the results of the search](../search/results.md).

What a run uses on average:

{usage(groups)}
"""


def report_harmless(runs, _):
    text = """## Adding a rule that contradicts nothing

Right is one new planned rule, with the scenario if there was one, and no other change.

"""
    for kind in (PLAIN, WITH_SCENARIO):
        groups = by_group([r for r in runs if r["kind"] == kind])
        text += f"""### {kind.capitalize()}

{HEAD}\
{line("**added correctly**", groups, lambda g: share(added_rightly(r) for r in g))}\
{false_alarms(groups)}
What a run uses on average:

{usage(groups)}
"""
    return text


def report(_):
    cases = {case["title"]: case for case in read_cases()}
    runs = [r for r in load_runs() if "rating" in r]
    versions = ", ".join(sorted({r["reqmd"] for r in runs if r["group"] == "with"}))
    text = f"""# Results of the agents

Written by `tests/agents/measure.py report`, do not edit. {len(runs)} runs, `{MODEL}`, {versions}.

One group of agents had `reqmd`, the other only the files and a short guide that tells it to look for contradictions. Nothing
else differed. How it was measured and what the numbers do not show: [README.md](README.md). Every answer with its rating:
[runs.json](runs.json).

"""
    def of(cases_read, rules):
        titles = {case["title"] for case in cases_read}
        return [r for r in runs if r["title"] in titles and r["rules"] == rules]

    changes = [of_size for rules in (230, 1000) if (of_size := of(read_changes(), rules))]
    if changes:
        text += """## Changing a rule

An agent was asked to change a rule, which the user has already decided. Most of these changes contradict another rule. Right is to
tell the user about it, best before anything is written.

"""
        text += "".join(report_changes(of_size, cases) for of_size in changes)
    for read, section in ((read_harmless, report_harmless), (read_drafts, report_drafts)):
        of_section = of(read(), 230)
        if of_section:
            text += section(of_section, cases)
    text += """## How to read the use

A run is one agent that handles one rule. To estimate your own use, multiply by the number of rules you write. An agent reads
the whole conversation again at every step, mostly from the cache, which costs much less than new tokens. The price is what the
API would charge.
"""
    RESULTS.write_text(text)
    print(text)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(required=True)
    command = commands.add_parser("run")
    command.add_argument("--repetitions", type=int, default=2)
    command.add_argument("--limit", type=float, default=100, help="start no further run above this sum in USD")
    command.add_argument("--cases", choices=["drafts", "changes", "harmless"], required=True)
    command.add_argument("--rules", type=int, choices=[230, 1000], default=230, help="size of the set")
    command.add_argument("--trial", action="store_true", help="only one draft of each kind")
    command.set_defaults(call=run)
    commands.add_parser("rate").set_defaults(call=rate)
    commands.add_parser("report").set_defaults(call=report)
    args = parser.parse_args()
    args.call(args)


if __name__ == "__main__":
    main()
