// The walk: what the system would do at each step of a story, worked out from the cards, the code and the tests.
//
//   node tools/walk/build.mjs <bundle folder> <project folder> --code <folder> [--code <folder>]...
//        [--results <file>] [--story <NN>]... [--who <Gate|Runner|...>] [--out file.json]
//
// Three things are tied together, and none of the ties is kept by hand in a list:
//
//   - A part's card names each thing it does as a behaviour, with a name after it:      - Lets a ticket land only when ... `landing:raw-results-decide`
//   - Code says which behaviour it carries out, above the function:          // carries out: landing:raw-results-decide
//   - A test says which behaviour it shows, above the test:                  // shows: landing:raw-results-decide
//   - A story's step names the behaviours it uses, in its Behaviour column.
//
// From those, each behaviour has a state that nobody asserts:
//
//   sketched   it is on the card, and no code says it carries it out
//   built      code carries it out, and no test shows it (or its tests were not run: give --results)
//   shown      a test shows it, and every such test passed
//   failing    a test that shows it failed
//
//   asked      it is asked of an agent, under a card's heading "What is asked of the agent". No test can show it:
//              the evidence is a benchmark, or what a Retro finds in the record
//
// A step that an agent or the user takes is judgement. Where it names behaviours, it is shown with what holds it,
// which are guarantees with a state, and what it is trusted with, which is what is asked.
//
// --results is what `cargo test` printed. Without it nothing is called shown.
//
// It fails, with exit code 1, when a marker or a step names a behaviour no card has, when two cards give one id,
// when a test that shows a behaviour was not among the results, or when such a test failed.
//
// It walks forwards, from a step to what shows it, and backwards: tests that show no behaviour, behaviours no
// step uses, and code that carries out a behaviour from a file bound to another part.
import fs from "node:fs";
import path from "node:path";

const args = process.argv.slice(2);
const [bundle, project] = args.filter((a, i) => !a.startsWith("--") && !(args[i - 1] || "").startsWith("--"));
const opt = (name) => args.flatMap((a, i) => (a === name ? [args[i + 1]] : []));
const codeRoots = opt("--code"), resultsFile = opt("--results")[0], only = opt("--story"), out = opt("--out")[0], who = opt("--who")[0];
if (!bundle || !project || !codeRoots.length) {
  console.error("usage: build.mjs <bundle folder> <project folder> --code <folder>... [--results <file>] [--story <NN>]... [--out file.json]");
  process.exit(2);
}
const slash = (p) => p.split(path.sep).join("/");
function walk(dir, skip, found = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) { if (!skip.includes(e.name)) walk(p, skip, found); } else found.push(p);
  }
  return found;
}
function front(text) {
  const m = text.match(/^---\n([\s\S]*?)\n---\n/);
  const f = {};
  if (m) for (const line of m[1].split("\n")) {
    const at = line.indexOf(":");
    if (at < 0) continue;
    let v = line.slice(at + 1).trim();
    if (v.startsWith("[") && v.endsWith("]")) v = v.slice(1, -1).split(",").map((s) => s.trim().replace(/^"|"$/g, "")).filter(Boolean);
    else v = v.replace(/^"|"$/g, "");
    f[line.slice(0, at).trim()] = v;
  }
  return f;
}

const problems = [], notes = [];
const ID = /[a-z][a-z-]*:[a-z0-9-]+/g;

// ---- The cards: behaviours on node cards, which file is bound to which node, and the stories.
const cards = new Map();
for (const p of walk(bundle, [])) {
  if (!p.endsWith(".md") || /(^|[\\/])(index|log)\.md$/.test(p)) continue;
  const text = fs.readFileSync(p, "utf8").replace(/\r\n/g, "\n");
  cards.set("/" + slash(path.relative(bundle, p)), { f: front(text), text });
}
const behaviours = new Map();
for (const [card, { f, text }] of cards) {
  if (f.type !== "Node") continue;
  let asked = false;
  for (const line of text.split("\n")) {
    if (line.startsWith("# ")) asked = /^# What is asked/.test(line);
    const hit = line.match(/^- (.+) `([a-z][a-z-]*:[a-z0-9-]+)`$/);
    const m = hit && [hit[0], hit[2], hit[1]];
    if (!m) continue;
    if (behaviours.has(m[1])) problems.push(`${m[1]} is given by two cards: ${behaviours.get(m[1]).card} and ${card}`);
    else behaviours.set(m[1], { id: m[1], says: m[2], card, part: f.title, asked, given: f.kind === "given", carried: [], tests: [], steps: [] });
  }
}
const boundTo = new Map();
for (const [, { f }] of cards) if (f.type === "Binding") for (const file of [].concat(f.files || [])) boundTo.set(file, f.node);

// ---- The code: what says it carries out a behaviour, what says it shows one, and every test there is.
const allTests = [];
for (const root of codeRoots) {
  for (const p of walk(path.join(project, root), ["target", "node_modules", ".git"])) {
    if (!p.endsWith(".rs")) continue;
    const file = slash(path.relative(project, p)), lines = fs.readFileSync(p, "utf8").split("\n");
    const fnAfter = (i) => { for (let k = i + 1; k < Math.min(lines.length, i + 8); k++) { const m = lines[k].match(/\bfn\s+(\w+)/); if (m) return m[1]; } return null; };
    lines.forEach((line, i) => {
      if (/^\s*#\[test\]/.test(line)) { const name = fnAfter(i); if (name) allTests.push({ test: name, file }); }
      const m = line.match(/^\s*\/\/\s*(carries out|shows):\s*(.+)$/);
      if (!m) return;
      const name = fnAfter(i);
      for (const id of m[2].match(ID) || []) {
        const b = behaviours.get(id);
        if (!b) { problems.push(`${file}:${i + 1} names ${id}, and no card gives a behaviour that id`); continue; }
        if (!name) { problems.push(`${file}:${i + 1} names ${id} above nothing: no function follows it`); continue; }
        if (m[1] === "shows") b.tests.push({ test: name, file });
        else {
          b.carried.push({ fn: name, file, line: i + 1 });
          const node = boundTo.get(file);
          if (node && node !== b.card && !b.given) notes.push(`${id} belongs to ${b.part}, and is carried out by ${name} in ${file}, which is bound to ${cards.get(node)?.f.title || node}`);
        }
      }
    });
  }
}

// ---- What the tests showed, if they were run.
let results = null;
if (resultsFile) {
  results = new Map();
  for (const line of fs.readFileSync(resultsFile, "utf8").split("\n")) {
    const m = line.match(/^test (\S+) \.\.\. (ok|FAILED|ignored)/);
    if (m) results.set(m[1].split("::").pop(), m[2]);
  }
  if (!results.size) problems.push(`${resultsFile} holds no test results`);
}
for (const b of behaviours.values()) {
  const got = b.tests.map((t) => ({ ...t, result: results ? results.get(t.test) ?? "not run" : "not run" }));
  b.tests = got;
  if (results) for (const t of got) {
    if (t.result === "not run") problems.push(`${t.test} in ${t.file} shows ${b.id}, and was not among the results`);
    if (t.result === "FAILED") problems.push(`${t.test} in ${t.file} shows ${b.id}, and failed`);
  }
  if (b.asked && (b.carried.length || got.length)) problems.push(`${b.id} is asked of an agent, and code or a test claims it. If code carries it out, it is a guarantee`);
  b.state = b.asked ? "asked"
    : got.some((t) => t.result === "FAILED") ? "failing"
    : got.length && got.every((t) => t.result === "ok") ? "shown"
    : b.carried.length || got.length ? "built"
    : "sketched";
  if (!b.asked && got.length && !b.carried.length) notes.push(`${b.id} has a test and no code says it carries it out`);
}

// ---- The stories: each step, and the behaviours it uses.
const RANK = { failing: 0, "no behaviour": 1, sketched: 2, built: 3, shown: 4 };
const stories = [];
let untagged = 0;
for (const [card, { f, text }] of [...cards].sort()) {
  if (f.type !== "Story") continue;
  const rows = text.split("\n").filter((l) => l.startsWith("|")).map((l) => l.split("|").slice(1, -1).map((c) => c.trim()));
  const head = rows[0] || [], col = (name) => head.indexOf(name);
  if (col("Behaviour") < 0 || !rows.slice(2).some((r) => r[col("Behaviour")])) { untagged += 1; continue; }
  const n = path.basename(card).slice(0, 2);
  if (only.length && !only.includes(n)) continue;
  const steps = rows.slice(2).map((r) => {
    const step = { n: r[col("#")], who: r[col("Who")], does: r[col("Does")], by: r[col("By")], part: r[col("Part")], uses: [], gaps: [] };
    const tag = r[col("Behaviour")] || "";
    for (const id of tag.match(ID) || []) {
      const b = behaviours.get(id);
      if (!b) { problems.push(`${card} step ${step.n} names ${id}, and no card gives a behaviour that id`); continue; }
      b.steps.push(`${n}.${step.n}`);
      step.uses.push(b);
    }
    for (const m of tag.matchAll(/none for ([^,;]+)/g)) step.gaps.push(m[1].trim());
    // What holds a step is the least of its guarantees. What it asks of an agent has no state to be the least of.
    const held = [...step.uses.filter((b) => !b.asked).map((b) => b.state), ...step.gaps.map(() => "no behaviour")].sort((a, b) => RANK[a] - RANK[b])[0];
    step.held = held || null;
    step.state = step.by !== "code" ? "judgement" : !step.uses.length && !step.gaps.length ? "not tagged" : held || "not tagged";
    return step;
  });
  const shown = who ? steps.filter((st) => st.who === who) : steps;
  if (shown.length) stories.push({ card, n, title: f.title, steps: shown });
}

// ---- Said.
const clip = (s, w) => (s.length > w ? s.slice(0, w - 1) + "…" : s);
for (const s of stories) {
  console.log(`\n${s.n}  ${s.title}\n`);
  for (const st of s.steps) {
    console.log(`  ${String(st.n).padStart(2)}  ${st.state.toUpperCase().padEnd(12)} ${st.who}: ${clip(st.does, 96)}`);
    if (st.state === "judgement" && !st.uses.length) { console.log("        names no behaviour"); continue; }
    if (st.state === "not tagged") { console.log(`        no behaviour is named for this step${st.part ? "" : ", and no part"}`); continue; }
    for (const b of st.uses) {
      if (b.asked) { console.log(`        ${"asked".padEnd(8)} ${b.part}: ${clip(b.says, 100)}\n                 the agent's own judgement; no test can show it   [${b.id}]`); continue; }
      const how = b.state === "shown" ? `shown by ${b.tests.map((t) => t.test).join(", ")}`
        : b.state === "failing" ? `FAILING: ${b.tests.filter((t) => t.result === "FAILED").map((t) => t.test).join(", ")}`
        : b.state === "built" ? (b.tests.length ? `has a test, not run: ${b.tests.map((t) => t.test).join(", ")}` : `carried out by ${b.carried.map((c) => `${c.fn} in ${c.file}`).join(", ")}; no test shows it`)
        : "on the card only; no code says it carries it out";
      console.log(`        ${b.state.padEnd(8)} ${b.part}: ${clip(b.says, 100)}`);
      console.log(`                 ${clip(how, 150)}   [${b.id}]`);
    }
    for (const g of st.gaps) console.log(`        ${"missing".padEnd(8)} ${g}: no behaviour on its card covers what this step has it do`);
  }
  const code = s.steps.filter((st) => st.state !== "judgement");
  const count = (state) => code.filter((st) => st.state === state).length;
  if (!who) console.log(`\n  ${s.steps.length} steps. ${s.steps.length - code.length} are an agent's or the user's judgement. Of the ${code.length} the code takes: ${["shown", "built", "sketched", "no behaviour", "not tagged", "failing"].map((k) => `${count(k)} ${k}`).filter((x) => !x.startsWith("0 ")).join(", ")}.`);
}

if (who) {
  const steps = stories.flatMap((s) => s.steps), judged = steps.filter((st) => st.state === "judgement");
  const n = (k) => judged.filter((st) => st.held === k).length;
  console.log(`\n${who}: ${steps.length} steps in ${stories.length} stories. ${judged.filter((st) => !st.uses.length).length} name no behaviour. By the least of the guarantees that hold each: ${["shown", "built", "sketched"].map((k) => `${n(k)} ${k}`).join(", ")}; ${judged.filter((st) => st.uses.length && !st.held).length} rest on the agent's judgement alone.`);
}
const all = [...behaviours.values()];
const tally = (state) => all.filter((b) => b.state === state).length;
const tagged = new Set(all.flatMap((b) => b.tests.map((t) => t.test)));
const orphans = allTests.filter((t) => !tagged.has(t.test));
console.log(`\nBehaviours: ${all.length} on ${new Set(all.map((b) => b.card)).size} cards. ${tally("asked")} are asked of an agent. Of the ${all.length - tally("asked")} that code is to carry out: ${tally("shown")} shown, ${tally("built")} built, ${tally("sketched")} sketched${tally("failing") ? `, ${tally("failing")} failing` : ""}.${results ? "" : " No test results were given, so nothing is called shown."}`);
console.log(`Backwards: ${orphans.length} of ${allTests.length} tests show no behaviour. ${all.filter((b) => !b.steps.length).length} behaviours are used by no step that names its behaviours. ${untagged} stories name no behaviours yet.`);
if (notes.length) console.log(`\nNoted (${notes.length}):\n${[...new Set(notes)].map((x) => "- " + x).join("\n")}`);
if (problems.length) console.log(`\nPROBLEMS (${problems.length}):\n${problems.map((x) => "- " + x).join("\n")}`);
else console.log("\nEvery behaviour that is named exists, and every test that shows one was accounted for.");

if (out) fs.writeFileSync(out, JSON.stringify({
  behaviours: all.map((b) => ({ id: b.id, says: b.says, card: b.card, part: b.part, state: b.state, asked: b.asked, carried: b.carried, tests: b.tests, steps: b.steps })),
  stories: stories.map((s) => ({ card: s.card, title: s.title, steps: s.steps.map((st) => ({ n: st.n, who: st.who, does: st.does, state: st.state, uses: st.uses.map((b) => b.id), gaps: st.gaps })) })),
  orphans, notes: [...new Set(notes)], problems,
}, null, 1));
process.exit(problems.length ? 1 : 0);
