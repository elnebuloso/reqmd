"use strict";

const $ = (id) => document.getElementById(id);

/** An element with text or children. What comes from a file is only ever set as text, except for the `html` of a rule. */
function el(tag, attributes = {}, ...children) {
  const made = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    if (typeof value === "function") made.addEventListener(name, value);
    else if (value !== null && value !== undefined && value !== false) made.setAttribute(name, value === true ? "" : value);
  }
  made.append(...children);
  return made;
}

const number = new Intl.NumberFormat("en");
const counted = (count, one, many) => `${number.format(count)} ${count === 1 ? one : many}`;
const capital = (text) => text.charAt(0).toUpperCase() + text.slice(1);

const HOLDING = ["active", "planned", "retiring"];
const GONE = ["replaced", "retired", "discarded"];
const STATES = [...HOLDING, ...GONE];
const mark = (state) => el("span", { class: `mark ${state}`, "aria-hidden": "true" });
const stateOf = (rule) => el("span", { class: "state" }, mark(rule.state), rule.state);

/* ---- the rules ---- */

let project = null;
let byId = new Map();

/** Takes a fresh answer and adds to each rule what the page searches in. */
function take(fresh) {
  project = fresh;
  byId = new Map(project.rules.map((rule) => [rule.id, rule]));
  for (const rule of project.rules) {
    rule.sought = [rule.id, rule.title, rule.text, rule.rationale ?? "", ...rule.tags].join("\n").toLowerCase();
  }
}

/* ---- what the address says: the view, the search, the filters and the chosen rule ---- */

/** Each filter with the values a rule has in it. */
const FACETS = {
  state: (rule) => [rule.state],
  domain: (rule) => [rule.domain],
  kind: (rule) => [rule.kind],
  tag: (rule) => rule.tags,
};
const STANDARD = () => ({ query: "", state: new Set(HOLDING), domain: new Set(), kind: new Set(), tag: new Set() });
const sameAs = (one, other) => one.size === other.size && [...one].every((value) => other.has(value));
const isFiltered = () => chosen.query !== "" || Object.keys(FACETS).some((facet) => !sameAs(chosen[facet], STANDARD()[facet]));
let chosen;

function readAddress() {
  const asked = new URLSearchParams(location.search);
  chosen = { ...STANDARD(), view: asked.get("view") === "rules" ? "rules" : "overview", query: asked.get("q") ?? "", rule: asked.get("rule") };
  for (const facet of Object.keys(FACETS)) {
    if (asked.has(facet)) chosen[facet] = new Set(asked.getAll(facet).filter(Boolean));
  }
}

/** Changes what is chosen. Every step but typing is one that the back button takes back. */
function choose(change, step = true) {
  chosen = { ...chosen, ...change };
  const asked = new URLSearchParams();
  if (chosen.view === "rules") {
    asked.set("view", "rules");
    if (chosen.query) asked.set("q", chosen.query);
    for (const facet of Object.keys(FACETS)) {
      if (sameAs(chosen[facet], STANDARD()[facet])) continue;
      // An empty value stands for "no state ticked", as leaving it out means the usual ones.
      for (const value of chosen[facet].size ? chosen[facet] : [""]) asked.append(facet, value);
    }
    if (chosen.rule) asked.set("rule", chosen.rule);
  }
  history[step ? "pushState" : "replaceState"](null, "", asked.size ? `/?${asked}` : "/");
  show();
}

const list = (filters) => () => choose({ ...STANDARD(), view: "rules", rule: null, ...filters });

/** Opens a rule and widens the filters that would hide it from the list beside it. */
function open(id) {
  const rule = byId.get(id);
  const change = { view: "rules", rule: id };
  if (rule && !passes(rule)) {
    Object.assign(change, STANDARD());
    if (!change.state.has(rule.state)) change.state = new Set([...HOLDING, rule.state]);
  }
  choose(change);
}

/** Replaces each ID of a known rule in the text below `node` by a link to it. */
function linkIds(node, own) {
  const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
  const texts = [];
  while (walker.nextNode()) if (!walker.currentNode.parentElement.closest("a")) texts.push(walker.currentNode);
  for (const text of texts) {
    const parts = text.data.split(/(?<![\p{L}\p{N}-])([A-Z][A-Z0-9]*-[A-Z][A-Z0-9]*-\d+)(?![\p{L}\p{N}]|-[\p{L}\p{N}])/u);
    if (parts.length === 1) continue;
    text.replaceWith(...parts.map((part, index) => (index % 2 && part !== own && byId.has(part) ? idLink(part) : part)));
  }
  return node;
}
const idLink = (id) => el("button", { type: "button", class: "link id", title: byId.get(id).title, click: () => open(id) }, id);

/* ---- overview ---- */

/** As many entries as fit beside the table, the rest is one click away. */
const LISTED = 6;
let allProblems = false;

function panel(title, entries, more, attributes = {}) {
  return entries.length ? [el("section", { class: "panel", ...attributes }, el("h2", {}, title), el("ul", {}, ...entries, ...more))] : [];
}

const moreButton = (count, click) => el("li", {}, el("button", { type: "button", class: "more", "data-key": "more", click }, `Show all ${number.format(count)}`));

function rulePanel(title, state) {
  const rules = project.rules.filter((rule) => rule.state === state);
  const entries = rules.slice(0, LISTED).map((rule) => el("li", {}, el("button", { type: "button", "data-key": rule.id, click: () => open(rule.id) },
    mark(state), el("span", { class: "entry" }, el("strong", {}, rule.title),
      el("span", { class: "dim" }, rule.reason ? `${rule.id}: ${rule.reason}` : rule.id)))));
  return panel(title, entries, rules.length > LISTED ? [moreButton(rules.length, list({ state: new Set([state]) }))] : []);
}

/** A problem reads `path: reason` or `path:line: reason`. */
function problemEntry(problem) {
  const cut = problem.indexOf(": ");
  const [place, reason] = [problem.slice(0, cut), problem.slice(cut + 2)];
  const rule = project.rules.find((rule) => rule.file === place.replace(/:\d+$/, ""));
  const entry = el("span", { class: "entry" }, el("span", { class: "id" }, place), el("span", {}, reason));
  return el("li", {}, rule ? el("button", { type: "button", "data-key": problem, click: () => open(rule.id) }, entry) : el("div", {}, entry));
}

function tellOverview() {
  const count = (test) => project.rules.filter(test).length;
  const holding = count((rule) => rule.state === "active" || rule.state === "retiring");
  const planned = count((rule) => rule.state === "planned");
  $("headline").textContent = `${number.format(holding)} ${holding === 1 ? "rule holds" : "rules hold"}, ${number.format(planned)} ${planned === 1 ? "is" : "are"} planned`;

  // A rule may name a domain that config.yaml does not know, which `check` reports.
  const domains = [...new Set([...Object.keys(project.domains), ...project.rules.map((rule) => rule.domain)])];
  const inDomain = new Map(domains.map((domain) => [domain, project.rules.filter((rule) => rule.domain === domain)]));
  // At most three rows of strokes, so that a large domain does not push the others off the screen.
  const each = Math.ceil(Math.max(...[...inDomain.values()].map((rules) => rules.length)) / 40) || 1;
  $("stroke").textContent = each === 1 ? "Each rule" : `One stroke for ${each} rules`;
  $("domains").replaceChildren(...domains.map((domain) => {
    const rules = inDomain.get(domain);
    const domainSet = new Set([domain]);
    const strokes = STATES.flatMap((state) => Array.from({ length: Math.ceil(rules.filter((rule) => rule.state === state).length / each) }, () => mark(state)));
    const cell = (states, name) => {
      const found = rules.filter((rule) => states.includes(rule.state)).length;
      return el("td", {}, found ? el("button", { type: "button", class: "number", "data-key": `${domain} ${name}`, "aria-label": `${found} ${name} in ${domain}`,
        click: list({ domain: domainSet, state: new Set(states) }) }, number.format(found)) : el("span", { class: "zero" }, "0"));
    };
    return el("tr", {},
      el("th", { scope: "row" }, el("button", { type: "button", class: "link", "data-key": domain, click: list({ domain: domainSet }) }, domain),
        el("span", { class: "dim" }, project.domains[domain] ?? "not in config.yaml")),
      el("td", { class: "strokes" }, el("div", { "aria-hidden": "true" }, ...strokes)),
      cell(["active"], "active"), cell(["planned"], "planned"), cell(["retiring"], "retiring"), cell(GONE, "that no longer hold"));
  }));

  const problems = project.problems;
  const shown = allProblems ? problems : problems.slice(0, LISTED);
  const more = shown.length < problems.length ? [moreButton(problems.length, () => { allProblems = true; keeping(tellOverview); })] : [];
  $("needs").replaceChildren(
    ...panel(counted(problems.length, "problem to fix", "problems to fix"), shown.map(problemEntry), more, { class: "panel problems", id: "problems", tabindex: "-1" }),
    ...rulePanel("Planned, not built yet", "planned"),
    ...rulePanel("Will be dropped", "retiring"));
  $("to-problems").textContent = counted(problems.length, "problem", "problems");
}

/* ---- the list ---- */

/** All words have to be there, and each filter with something ticked has to fit. */
function passes(rule, except) {
  return Object.entries(FACETS).every(([facet, valuesOf]) => facet === except || !chosen[facet].size || valuesOf(rule).some((value) => chosen[facet].has(value)))
    && chosen.query.toLowerCase().split(/\s+/).every((word) => rule.sought.includes(word));
}

/** Each option tells how many rules it would show with the other filters as they are. */
function tellFilters() {
  const groups = [["state", "State", STATES, {}], ["domain", "Domain", Object.keys(project.domains), project.domains],
    ["kind", "Kind", Object.keys(project.kinds), project.kinds], ["tag", "Tag", Object.keys(project.tags), project.tags]];
  $("filters").replaceChildren(...groups.flatMap(([facet, title, known, sentences]) => {
    const fitting = project.rules.filter((rule) => passes(rule, facet));
    const values = [...new Set([...known, ...project.rules.flatMap(FACETS[facet]), ...chosen[facet]])];
    if (!values.length) return [];
    return [el("fieldset", {}, el("legend", {}, title), ...values.map((value) => el("label", { title: sentences[value] },
      el("input", { type: "checkbox", "data-key": `${facet} ${value}`, checked: chosen[facet].has(value), change: ({ target }) => {
        const next = new Set(chosen[facet]);
        if (target.checked) next.add(value); else next.delete(value);
        choose({ [facet]: next });
      } }),
      ...(facet === "state" ? [mark(value)] : []), el("span", {}, value),
      el("span", { class: "dim" }, number.format(fitting.filter((rule) => FACETS[facet](rule).includes(value)).length)))))];
  }));
}

function tellList() {
  const found = project.rules.filter((rule) => passes(rule));
  $("rows").replaceChildren(...found.map((rule) => el("li", {}, el("button", { type: "button", "data-key": rule.id, click: () => open(rule.id) },
    el("span", { class: "id" }, rule.id),
    el("span", { class: "entry" }, el("strong", {}, rule.title), el("span", { class: "summary" }, rule.summary)),
    stateOf(rule)))));
  $("rows").style.setProperty("--id-width", `${Math.max(0, ...found.map((rule) => rule.id.length)) + 0.5}ch`);
  $("none").hidden = found.length > 0;
  $("shown").textContent = `${number.format(found.length)} of ${counted(project.rules.length, "rule", "rules")}`;
  $("reset").hidden = !isFiltered();
  markChosen();
}

function markChosen() {
  for (const { firstChild: row } of $("rows").children) row.toggleAttribute("aria-current", row.dataset.key === chosen.rule);
}

/* ---- one rule ---- */

const part = (title, ...content) => el("div", { class: "part" }, el("span", { class: "dim" }, title), ...content);

function tellRule() {
  const detail = $("detail");
  detail.hidden = !chosen.rule;
  if (!chosen.rule) return detail.replaceChildren();
  const close = el("button", { type: "button", class: "close", "data-key": "close", click: closeRule }, "Close");
  const rule = byId.get(chosen.rule);
  if (!rule) {
    return detail.replaceChildren(el("div", { class: "about" }, el("span", { class: "id" }, chosen.rule), close), el("p", {}, "There is no rule with this ID, or its file cannot be read."));
  }
  const text = el("div", { class: "text" });
  text.innerHTML = rule.html;
  const sentence = (words) => linkIds(el("span", {}, words), rule.id);
  const why = { retiring: "Why it will be dropped", discarded: "Why it will not be built" }[rule.state] ?? "Why it no longer holds";
  const links = Map.groupBy(rule.links, (link) => link.label);
  return detail.replaceChildren(
    el("div", { class: "about" }, el("span", { class: "id" }, rule.id), stateOf(rule), close),
    el("h2", {}, rule.title),
    linkIds(text, rule.id),
    ...(rule.rationale ? [part("Why it exists", sentence(rule.rationale))] : []),
    ...(rule.reason ? [part(why, sentence(rule.reason))] : []),
    ...[...links].map(([label, targets]) => part(capital(label), ...targets.map(({ id }) => {
      const target = byId.get(id);
      if (!target) return el("span", {}, `${id} (not found)`);
      const state = target.state === "active" ? "" : ` (${target.state})`;
      return el("span", {}, idLink(id), ` ${target.title}${state}`);
    }))),
    ...(rule.tags.length ? [part("Tags", el("span", {}, rule.tags.join(", ")))] : []),
    el("span", { class: "id file" }, rule.file));
}

function closeRule() {
  const id = chosen.rule;
  choose({ rule: null });
  [...$("rows").querySelectorAll("button")].find((row) => row.dataset.key === id)?.focus();
}

/* ---- the page ---- */

/** Draws anew and leaves the focus and the scroll positions where they were. */
function keeping(draw) {
  const places = ["overview", "filters", "list", "detail"].map((id) => [$(id), $(id).scrollTop]);
  const active = document.activeElement;
  const area = active?.dataset.key !== undefined && active.closest("[id]");
  draw();
  for (const [place, top] of places) place.scrollTop = top;
  if (area && !active.isConnected) {
    const again = area.isConnected ? area : document;
    [...again.querySelectorAll("[data-key]")].find((one) => one.dataset.key === active.dataset.key)?.focus({ preventScroll: true });
  }
}

let drawn = {};

function show(fresh = false) {
  const before = drawn;
  drawn = chosen;
  const some = project.rules.length > 0 || project.problems.length > 0;
  for (const id of ["views", "query"]) $(id).hidden = !some;
  $("nothing").hidden = some;
  $("overview").hidden = !some || chosen.view !== "overview";
  $("rules").hidden = !some || chosen.view !== "rules";
  $("to-problems").hidden = !project.problems.length;
  $("version").textContent = project.version;
  $("version").title = project.path;
  document.title = `${chosen.view === "rules" && chosen.rule ? `${chosen.rule} – ` : ""}${project.path.split("/").pop() || "/"} – reqmd`;
  $("to-overview").toggleAttribute("aria-current", chosen.view === "overview");
  $("to-rules").toggleAttribute("aria-current", chosen.view === "rules");
  if ($("query").value !== chosen.query) $("query").value = chosen.query;

  const filters = fresh || before.query !== chosen.query || Object.keys(FACETS).some((facet) => before[facet] !== chosen[facet]);
  const another = before.rule !== chosen.rule;
  keeping(() => {
    if (fresh) tellOverview();
    if (filters) { tellFilters(); tellList(); }
    if (another || fresh) { markChosen(); tellRule(); }
  });
  if (filters && !fresh) $("list").scrollTop = 0;
  if (another && chosen.rule) {
    $("detail").scrollTop = 0;
    if (!fresh) $("detail").focus({ preventScroll: true });
    $("rows").querySelector("[aria-current]")?.scrollIntoView({ block: "nearest" });
  }
}

function trouble(text) {
  $("trouble").hidden = !text;
  if ($("trouble").textContent !== text) $("trouble").textContent = text;
}

async function ask() {
  let response;
  try {
    response = await fetch("/api/rules");
  } catch {
    throw new Error("reqmd does not answer. It may have been stopped: start `reqmd browser` again in the terminal.");
  }
  const text = await response.text();
  if (!response.ok) throw new Error(JSON.parse(text).error);
  return text;
}

const PAUSE = 60_000;
let timer;
let answered = "";

/** Asks anew while somebody looks at the page. */
async function refresh() {
  clearTimeout(timer);
  if (document.hidden) return;
  try {
    const answer = await ask();
    trouble("");
    // Without news, whoever reads or selects something is not disturbed.
    if (answer !== answered) {
      answered = answer;
      take(JSON.parse(answer));
      show(true);
    }
  } catch (error) {
    trouble(error.message);
  }
  clearTimeout(timer);
  timer = setTimeout(refresh, PAUSE);
}

function nameTheme() {
  const other = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
  $("theme").setAttribute("aria-label", `Switch to ${other} mode`);
  $("theme").title = `Switch to ${other} mode`;
  return other;
}
$("theme").addEventListener("click", () => {
  const theme = nameTheme();
  setTheme(theme);
  nameTheme();
  try {
    localStorage.setItem("theme", theme);
  } catch {
    // The choice then holds until the page is loaded again.
  }
});

document.addEventListener("visibilitychange", refresh);
addEventListener("popstate", () => { readAddress(); if (project) show(); });
$("to-overview").addEventListener("click", () => choose({ ...STANDARD(), view: "overview", rule: null }));
$("to-rules").addEventListener("click", () => choose({ view: "rules" }));
$("to-problems").addEventListener("click", () => {
  if (chosen.view !== "overview") choose({ ...STANDARD(), view: "overview", rule: null });
  $("problems").scrollIntoView({ block: "nearest" });
  $("problems").focus({ preventScroll: true });
});
// The first letter leaves the overview, which is a step to go back from, the others are not.
$("query").addEventListener("input", ({ target }) => choose({ view: "rules", query: target.value }, chosen.view !== "rules"));
$("reset").addEventListener("click", () => { choose(STANDARD()); $("query").focus(); });
$("filters").addEventListener("submit", (event) => event.preventDefault());
$("to-filters").addEventListener("click", ({ target }) => {
  target.setAttribute("aria-expanded", String($("filters").classList.toggle("open")));
});
addEventListener("keydown", (event) => {
  if (event.key === "Escape" && chosen.view === "rules" && chosen.rule && event.target !== $("query")) closeRule();
});

nameTheme();
readAddress();
refresh();
