// The code graph: what the code is, tied to what the map says it should be.
//
//   node tools/code-graph/build.mjs <bundle folder> <project folder> --code <folder> [--code <folder>]... [--out file.json]
//
// The ontology says what parts there are and how they connect. A Binding card says which files realise a node.
// This tool reads the code under each --code folder, works out which file depends on which, lifts that to the
// nodes the files are bound to, and holds the result up against the map.
//
// It fails, with exit code 1, when:
//   - a file of the code belongs to no node, or to two;
//   - a binding names a file that is not there, or a node that has no card;
//   - a node whose card says what it `uses` depends on something else.
//
// It reports, and does not fail, when:
//   - a node whose card says what it `intends_to_use` depends on something else. That is a rule not yet settled:
//     it becomes `uses` when the node has a spec;
//   - only a file's tests reach another node. Tests set up whatever they need.
//
// A node may always use what it is part of: the ground its whole stands on.
import fs from "node:fs";
import path from "node:path";

const args = process.argv.slice(2);
const [bundle, project] = args.filter((a, i) => !a.startsWith("--") && !(args[i - 1] || "").startsWith("--"));
const opt = (name) => args.flatMap((a, i) => (a === name ? [args[i + 1]] : []));
const out = opt("--out")[0];
const codeRoots = opt("--code");
if (!bundle || !project || !codeRoots.length) {
  console.error("usage: build.mjs <bundle folder> <project folder> --code <folder> [--code <folder>]... [--out file.json]");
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

// ---- The cards: Binding cards, and the nodes they are bound to.
function front(text) {
  const m = text.replace(/\r\n/g, "\n").match(/^---\n([\s\S]*?)\n---\n/);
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
const cards = new Map();
for (const p of walk(bundle, [])) {
  if (!p.endsWith(".md") || /(^|[\\/])(index|log)\.md$/.test(p)) continue;
  cards.set("/" + slash(path.relative(bundle, p)), front(fs.readFileSync(p, "utf8")));
}
const list = (v) => (v === undefined ? undefined : [].concat(v));
const title = (n) => cards.get(n)?.title || n;
const bindings = [...cards].filter(([, f]) => f.type === "Binding").map(([card, f]) => ({ card, node: f.node, files: list(f.files) || [], state: f.state || "unverified", realisation: f.realisation || "own" }));

// ---- The code.
const CODE = /\.(rs|html|js|mjs|ts|py|cs|toml)$/;
const files = codeRoots.flatMap((r) => walk(path.join(project, r), ["target", "node_modules", ".git"])).map((p) => slash(path.relative(project, p))).filter((p) => CODE.test(p)).sort();

const problems = [];
const notes = [];
const owner = new Map();
for (const b of bindings) {
  if (!cards.has(b.node)) problems.push(`${b.card}: it is bound to ${b.node}, and there is no such card`);
  for (const f of b.files) {
    if (!fs.existsSync(path.join(project, f))) { problems.push(`${b.card}: it names ${f}, which is not there`); continue; }
    if (owner.has(f)) problems.push(`${f}: bound to two nodes, ${owner.get(f).node} and ${b.node}`);
    else owner.set(f, b);
  }
}
for (const f of files) if (!owner.has(f)) problems.push(`${f}: belongs to no node. A file is bound to exactly one`);

// ---- What depends on what, read from the code. One reader for each language; Rust is the first.
// A reader returns what a file uses, each marked as used by the file's own code or only by its tests.
function rustCrate(file) {
  let dir = path.dirname(path.join(project, file));
  while (dir.length >= project.length && !fs.existsSync(path.join(dir, "Cargo.toml"))) dir = path.dirname(dir);
  if (!fs.existsSync(path.join(dir, "Cargo.toml"))) return null;
  const name = (fs.readFileSync(path.join(dir, "Cargo.toml"), "utf8").match(/^name\s*=\s*"([^"]+)"/m) || [])[1] || "";
  return { root: slash(path.relative(project, dir)), lib: name.replace(/-/g, "_") };
}
function rustDeps(file) {
  const c = rustCrate(file);
  if (!c) return [];
  const whole = fs.readFileSync(path.join(project, file), "utf8").replace(/\/\/[^\n]*/g, "");
  const inSrc = file.startsWith(c.root + "/src/");
  const inLib = inSrc && !file.includes("/src/bin/") && !file.endsWith("/src/main.rs");
  // A file's tests are its test modules, each from its opening brace to the one that closes it, or the whole of
  // a file under tests/. What follows a test module is the file's own code again.
  let [own, tests] = [whole, ""];
  if (inSrc) {
    own = "";
    let at = 0;
    for (const m of whole.matchAll(/#\[cfg\(test\)\]\s*\n\s*mod \w+\s*\{/g)) {
      if (m.index < at) continue;
      let [depth, i] = [0, m.index + m[0].length - 1];
      for (; i < whole.length; i++) {
        const c = whole[i];
        // A brace inside text is not a brace of the code, so text is stepped over: "…", r#"…"#, and '{'.
        const raw = c === "r" && /^r#*"/.exec(whole.slice(i, i + 12));
        if (raw && !/\w/.test(whole[i - 1] || "")) {
          const close = '"' + "#".repeat(raw[0].length - 2);
          const end = whole.indexOf(close, i + raw[0].length);
          i = end < 0 ? whole.length : end + close.length - 1;
        } else if (c === '"') {
          for (i += 1; i < whole.length && whole[i] !== '"'; i++) if (whole[i] === "\\") i += 1;
        } else if (c === "'") {
          const ch = /^'(\\.[^']*|[^'\\])'/.exec(whole.slice(i, i + 12));
          if (ch) i += ch[0].length - 1;
        } else if (c === "{") depth += 1;
        else if (c === "}" && --depth === 0) break;
      }
      own += whole.slice(at, m.index);
      tests += whole.slice(m.index, i + 1);
      at = i + 1;
    }
    own += whole.slice(at);
  }
  const parts = inSrc ? [[own, false], [tests, true]] : [[whole, true]];
  const found = new Map();
  for (const [text, test] of parts) {
    const names = new Set();
    const take = (re) => { for (const m of text.matchAll(re)) names.add(m[1]); };
    if (inLib) take(/\bcrate::(\w+)/g);
    take(new RegExp(`\\b${c.lib}::(\\w+)`, "g"));
    for (const m of text.matchAll(new RegExp(`\\b(?:${inLib ? "crate|" : ""}${c.lib})::\\{([^}]*)\\}`, "g"))) for (const part of m[1].split(",")) { const n = part.trim().match(/^(\w+)/); if (n) names.add(n[1]); }
    const targets = [...names].map((n) => `${c.root}/src/${n}.rs`);
    for (const m of text.matchAll(/^mod (\w+);/gm)) { const dir = path.posix.dirname(file); targets.push(`${dir}/${m[1]}.rs`, `${dir}/${m[1]}/mod.rs`); }
    for (const t of targets) if (t !== file && fs.existsSync(path.join(project, t)) && !(found.has(t) && found.get(t) === false)) found.set(t, test);
  }
  return [...found].map(([to, test]) => ({ to, test }));
}
const readers = { rs: rustDeps };
const fileEdges = [];
for (const f of files) for (const d of (readers[f.split(".").pop()] || (() => []))(f)) fileEdges.push({ from: f, to: d.to, test: d.test });

// ---- Lifted to the nodes, and held up against the map.
const nodeOf = (f) => owner.get(f)?.node;
const edges = new Map();
for (const e of fileEdges) {
  const [na, nb] = [nodeOf(e.from), nodeOf(e.to)];
  if (!na || !nb || na === nb) continue;
  const key = `${na} -> ${nb}`;
  if (!edges.has(key)) edges.set(key, { from: na, to: nb, because: [], in_tests: [] });
  edges.get(key)[e.test ? "in_tests" : "because"].push(`${e.from} uses ${e.to}`);
}
// What a node is part of, and what that is part of, to the top.
function wholes(n) {
  const up = [];
  for (let p = cards.get(n)?.part_of; p && !up.includes(p); p = cards.get(p)?.part_of) up.push(p);
  return up;
}
for (const e of edges.values()) {
  const card = cards.get(e.from) || {};
  const [uses, intends] = [list(card.uses), list(card.intends_to_use)];
  e.tests_only = e.because.length === 0;
  e.standing = wholes(e.from).includes(e.to) ? "its ground"
    : e.tests_only ? "tests only"
    : uses ? (uses.includes(e.to) ? "as the map says" : "against the map")
    : intends ? (intends.includes(e.to) ? "as intended" : "not as intended")
    : "not judged";
  if (e.standing === "against the map") problems.push(`${title(e.from)} depends on ${title(e.to)}, and its card does not say it uses it. For instance: ${e.because[0]}`);
  if (e.standing === "not as intended") notes.push(`${title(e.from)} depends on ${title(e.to)}, which is not what its card intends. For instance: ${e.because[0]}`);
}

// ---- The taxonomy: the kinds of thing the code is made of, from the card that names them. A row of its table
// is a kind, a pattern for a path in backticks, and how it is drawn. A file is of the first kind it fits.
const kinds = [];
for (const [card, f] of cards) {
  if (f.type !== "Taxonomy") continue;
  for (const line of fs.readFileSync(path.join(bundle, card.slice(1)), "utf8").split("\n")) {
    const cells = line.split("|").map((c) => c.trim());
    const m = (cells[2] || "").match(/^`(.+)`$/);
    if (cells.length < 5 || !m) continue;
    const fits = new RegExp("^" + m[1].split("*").map((s) => s.replace(/[.+?^${}()|[\]\\]/g, "\\$&")).join(".*") + "$");
    kinds.push({ kind: cells[1], drawn: cells[3], card, fits });
  }
}
const kindOf = (f) => kinds.find((k) => k.fits.test(f))?.kind || null;
if (!kinds.length) notes.push("The map has no taxonomy card, so nothing in the code has a kind.");
else for (const f of files) if (!kindOf(f)) problems.push(`${f} is of no kind the taxonomy names`);
const kindsSeen = [...new Set(kinds.map((k) => k.kind))].map((kind) => ({ kind, drawn: kinds.find((k) => k.kind === kind).drawn, card: kinds.find((k) => k.kind === kind).card, count: files.filter((f) => kindOf(f) === kind).length }));

const nodes = [...new Set(bindings.map((b) => b.node))].sort().map((n) => ({
  node: n, title: title(n),
  rule: list(cards.get(n)?.uses) ? "enforced" : list(cards.get(n)?.intends_to_use) ? "intended" : "none",
  files: files.filter((f) => nodeOf(f) === n).map((f) => ({ file: f, kind: kindOf(f), lines: fs.readFileSync(path.join(project, f), "utf8").split("\n").length })),
  state: bindings.find((b) => b.node === n).state,
}));
if (out) fs.writeFileSync(out, JSON.stringify({ kinds: kindsSeen, nodes, edges: [...edges.values()], files: fileEdges, problems, notes }, null, 1));

const real = [...edges.values()].filter((e) => !e.tests_only);
console.log(`${files.length} files of code in ${nodes.length} nodes. Between nodes: ${real.length} dependencies in the code itself, ${edges.size - real.length} more in tests only.`);
for (const n of nodes) {
  const mine = real.filter((e) => e.from === n.node && e.standing !== "its ground").map((e) => title(e.to) + (e.standing === "not as intended" || e.standing === "against the map" ? "*" : ""));
  console.log(`  ${n.title.padEnd(12)} ${String(n.files.length).padStart(2)} files ${String(n.files.reduce((s, f) => s + f.lines, 0)).padStart(5)} lines  rule ${n.rule.padEnd(9)} uses: ${mine.join(", ") || "nothing"}`);
}
if (notes.length) {
  console.log(`\n${notes.length} not as intended (marked *). These do not fail: the rule is not yet settled.`);
  for (const p of notes) console.log("  " + p);
}
if (problems.length) {
  console.log(`\n${problems.length} problem${problems.length === 1 ? "" : "s"}:`);
  for (const p of problems) console.log("  " + p);
  process.exit(1);
}
console.log("\nThe code is as the map says: every file belongs to one node, and no node with a settled rule depends on what it does not say it uses.");
