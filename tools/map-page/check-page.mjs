// Runs the page's script against a minimal stand-in for the browser, to catch errors before publishing.
// Usage: node check-page.mjs <page.html>
import { readFileSync } from "node:fs";
import vm from "node:vm";

const html = readFileSync(process.argv[2], "utf8");
const script = html.slice(html.lastIndexOf("<script>") + 8, html.lastIndexOf("</script>"));
const staticNodeIds = [...html.matchAll(/class="node[^"]*" data-id="([^"]+)"/g)].map((m) => m[1]);

function element(tag) {
  const e = {
    tag, children: [], dataset: {}, attrs: {}, listeners: {}, _text: "",
    classList: { _s: new Set(), add(c) { this._s.add(c); }, toggle(c, on) { on ? this._s.add(c) : this._s.delete(c); }, contains(c) { return this._s.has(c); } },
    set className(v) { this._class = v; }, get className() { return this._class ?? ""; },
    set textContent(v) { this._text = String(v); this.children = []; }, get textContent() { return this._text; },
    appendChild(c) { this.children.push(c); return c; },
    setAttribute(k, v) { this.attrs[k] = String(v); if (k === "data-id") this.dataset.id = String(v); if (k === "class") this._class = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    addEventListener(t, fn) { (this.listeners[t] ??= []).push(fn); },
    querySelector(sel) { return find(this, sel)[0] ?? (sel === "defs" ? element("defs") : null); },
    querySelectorAll(sel) { return find(this, sel); },
  };
  return e;
}
function matches(e, sel) {
  if (sel.startsWith(".")) return (e.className || "").split(/\s+/).includes(sel.slice(1));
  return e.tag === sel;
}
function find(root, sel) {
  const last = sel.trim().split(/\s+/).pop();
  const out = [];
  const walk = (n) => { for (const c of n.children) { if (matches(c, last)) out.push(c); walk(c); } };
  walk(root);
  return out;
}

const body = element("body");
const byId = {};
for (const id of ["detail", "rows", "arts", "stories", "whole", "stamp", "summary", "check-title", "check-problems", "check-notes", "up", "trail"]) { byId[id] = element("div"); body.appendChild(byId[id]); }
const sheet = element("div"); sheet.className = "sheet"; body.appendChild(sheet);
const svg = element("svg"); sheet.appendChild(svg);
for (const id of staticNodeIds) { const g = element("g"); g.className = "node"; g.dataset.id = id; svg.appendChild(g); }

const document = {
  getElementById: (id) => byId[id] ?? null,
  createElement: (t) => element(t),
  createElementNS: (_ns, t) => element(t),
  createTextNode: (t) => ({ tag: "#text", children: [], _text: t }),
  querySelector: (sel) => body.querySelector(sel),
  querySelectorAll: (sel) => body.querySelectorAll(sel),
};

const ctx = vm.createContext({ document, console });
vm.runInContext(script + "\n;globalThis.__api = { NODES, CONNS, ARTS, STORIES, JOURNEYS, LAYOUT, select, SUB, openLevel };", ctx);
const { NODES, CONNS, ARTS, STORIES, JOURNEYS, LAYOUT, select, SUB, openLevel } = ctx.__api;

const problems = [];
const parts = Object.keys(NODES).filter((k) => !NODES[k].outside && !NODES[k].parent && k !== "cope");
for (const c of CONNS) {
  if (!NODES[c.from] || !NODES[c.to]) problems.push(`connection ${c.id} has an unknown end`);
  if (!LAYOUT.conns[c.id]) problems.push(`connection ${c.id} is not drawn`);
  if (!c.carries) problems.push(`connection ${c.id} carries nothing`);
  for (const a of c.arts) if (!ARTS[a]) problems.push(`connection ${c.id} names unknown artifact ${a}`);
}
for (const id of Object.keys(NODES)) if (id !== "cope" && !NODES[id].parent && !LAYOUT.nodes[id]) problems.push(`node ${id} is not drawn`);
for (const [id, a] of Object.entries(ARTS)) for (const p of [...a.by, ...a.readers]) if (!NODES[p]) problems.push(`artifact ${id} names unknown part ${p}`);
for (const [id, s] of Object.entries(STORIES)) for (const [who, , conns] of s.steps) {
  if (s.level) { if (!NODES[who]) problems.push(`story ${id} has unknown actor ${who}`); continue; }
  if (!NODES[who]) problems.push(`story ${id} has unknown actor ${who}`);
  for (const cid of conns) {
    const c = CONNS.find((x) => x.id === cid);
    if (!c) problems.push(`story ${id} uses unknown connection ${cid}`);
    else if (c.from !== who && c.to !== who) problems.push(`story ${s.n} step by ${who} uses ${cid}, which does not touch ${who}`);
  }
}
for (const jn of Object.values(JOURNEYS)) for (const st of jn.steps) for (const sid of st[2]) if (!STORIES[sid]) problems.push(`journey opens unknown story ${sid}`);

// Exercise every view.
for (const id of Object.keys(NODES)) select("node", id);
for (const c of CONNS) select("conn", c.id);
for (const id of Object.keys(ARTS)) select("art", id);
for (const [id, s] of Object.entries(STORIES)) { select("story", id); s.steps.forEach((_, i) => select("story", id, i)); }
for (const id of Object.keys(JOURNEYS)) select("journey", id);

// Open each level and exercise every view again from inside it.
for (const id of Object.keys(SUB)) {
  select("node", "cope");
  openLevel(id);
  const drawn = svg.querySelectorAll(".node").length;
  if (drawn !== SUB[id].parts.length) problems.push(`inside ${id}: ${drawn} parts drawn, ${SUB[id].parts.length} expected`);
  for (const p of SUB[id].parts) select("node", p);
  for (const c of CONNS) select("conn", c.id);
  for (const [sid, s] of Object.entries(STORIES)) { openLevel(id); select("story", sid); s.steps.forEach((_, i) => select("story", sid, i)); }
  console.log(`inside ${id}: ${drawn} parts, ${svg.querySelectorAll(".edge").length} hand-offs, ${svg.querySelectorAll(".port").length} ports`);
  select("node", "cope");
}

console.log(`parts: ${parts.join(", ")}`);
console.log(`connections: ${CONNS.length}, artifacts: ${Object.keys(ARTS).length}, stories: ${Object.keys(STORIES).length}`);
console.log(`graph elements drawn: ${svg.querySelectorAll(".node").length} nodes, ${svg.querySelectorAll(".conn").length} connections`);
console.log(problems.length ? `PROBLEMS (${problems.length}):\n- ` + problems.join("\n- ") : "no problems found");
