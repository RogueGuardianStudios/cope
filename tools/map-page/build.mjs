// Builds the browsable map page from the map's own files, and walks every story against the map.
//
//   node tools/map-page/build.mjs <map folder> <output html>
//
// The map files are the source. This reads them, checks them, and fills template.html with the result,
// so the page can never say something the files do not. It exits 1 when a check finds a problem.
//
// It is a bootstrap tool, written in JavaScript because it only draws a page. The checks in it are the
// first sketch of the story-walking tool, which belongs in the Rust core once that exists.
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [mapDir, outFile] = process.argv.slice(2);
if (!mapDir || !outFile) {
  console.error("usage: node build.mjs <map folder> <output html>");
  process.exit(2);
}

// ---------------------------------------------------------------------------------------------
// Reading an OKF file

const plain = (s) => s.replace(/\[([^\]]+)\]\([^)]*\)/g, "$1").replace(/\*\*/g, "").replace(/`/g, "").trim();

const frontProblems = [];
function readCard(file) {
  const text = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const front = {};
  let body = text;
  if (text.startsWith("---\n")) {
    const end = text.indexOf("\n---\n", 4);
    for (const line of text.slice(4, end).split("\n")) {
      const at = line.indexOf(":");
      if (at < 0) continue;
      const key = line.slice(0, at).trim();
      const value = line.slice(at + 1).trim();
      // The cards are OKF, so their front matter must be YAML that any tool reads the same way. This reader takes a
      // small part of YAML: one key to a line, with a value that is quoted, a list or a set in brackets, or plain text
      // that YAML cannot read as anything else. A line outside that is a problem, not something to guess at.
      const quoted = value.startsWith('"');
      const bracketed = /^\[.*\]$/.test(value) || /^\{.*\}$/.test(value);
      if (!/^[A-Za-z_][\w-]*$/.test(key)) frontProblems.push(`${file}: the front matter line "${line.slice(0, 40)}" has no plain key.`);
      else if (quoted) { try { JSON.parse(value); } catch { frontProblems.push(`${file}: the value of ${key} is quoted and does not close properly.`); } }
      else if (!bracketed && (/: | #/.test(value) || /^['&*!|>%@`]/.test(value))) frontProblems.push(`${file}: the value of ${key} must be quoted, or YAML reads it as something else.`);
      front[key] = quoted ? JSON.parse(value) : /^\[.*\]$/.test(value) ? value.slice(1, -1).split(",").map((v) => v.trim()).filter(Boolean) : value;
    }
    body = text.slice(end + 5);
    if (!front.type) frontProblems.push(`${file}: no type.`);
    if (front.status && !["draft", "stable", "deprecated"].includes(front.status)) frontProblems.push(`${file}: status is ${front.status}, which is not draft, stable or deprecated.`);
  } else if (!/[\\/](index|log)\.md$/.test(file)) frontProblems.push(`${file}: no front matter.`);
  const sections = {};
  let name = "";
  for (const line of body.split("\n")) {
    const heading = /^# (.+)$/.exec(line);
    if (heading) name = heading[1].trim();
    else (sections[name] ??= []).push(line);
  }
  return { front, sections };
}

const paragraphs = (lines = []) => lines.join("\n").split(/\n\s*\n/).map((p) => plain(p.replace(/\n/g, " "))).filter(Boolean);
const bullets = (lines = []) => lines.filter((l) => /^(- |\d+\. )/.test(l)).map((l) => plain(l.replace(/^(- |\d+\. )/, "")));
const tableRows = (lines = []) =>
  lines
    .filter((l) => l.startsWith("|") && !/^\|\s*-/.test(l))
    .slice(1)
    .map((l) => l.split("|").slice(1, -1).map((c) => c.trim()));
const slug = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
const idOfPath = (p) => basename(p, ".md");

// ---------------------------------------------------------------------------------------------
// The map

const cope = readCard(join(mapDir, "cope.md"));
const NODES = {
  cope: { title: cope.front.title, kind: cope.front.kind, state: cope.front.state, purpose: paragraphs(cope.sections.Purpose).join(" "), behaviours: bullets(cope.sections.Behaviours) },
};
const partIds = tableRows(cope.sections.Parts).map((r) => idOfPath(/\(([^)]+)\)/.exec(r[0])[1]));
for (const id of partIds) {
  const card = readCard(join(mapDir, `${id}.md`));
  NODES[id] = {
    title: card.front.title,
    kind: card.front.kind,
    nature: card.front.nature,
    state: card.front.state,
    purpose: paragraphs(card.sections.Purpose).join(" "),
    behaviours: [...bullets(card.sections.Behaviours), ...bullets(card.sections["What it cannot do"]).map((b) => "Cannot: " + b.charAt(0).toLowerCase() + b.slice(1))],
  };
}
for (const [name, what] of tableRows(cope.sections["Outside parties"])) NODES[slug(name)] = { title: name, outside: plain(what), nature: name === "User" ? "person" : "code" };

// A part that has parts of its own: the level inside it.
const SUB = {};
for (const id of partIds) {
  const card = readCard(join(mapDir, `${id}.md`));
  if (!card.sections.Parts) continue;
  const ids = [];
  for (const r of tableRows(card.sections.Parts)) {
    const file = idOfPath(/\(([^)]+)\)/.exec(r[0])[1]);
    const c = readCard(join(mapDir, id, file + ".md"));
    NODES[id + "-" + file] = { title: c.front.title, kind: c.front.kind, nature: c.front.nature, state: c.front.state, purpose: paragraphs(c.sections.Purpose).join(" "), behaviours: bullets(c.sections.Behaviours), parent: id, steps: 0 };
    ids.push(id + "-" + file);
  }
  SUB[id] = { parts: ids, edges: [], ports: {}, exact: [], split: [], unplaced: [], shared: [], steps: 0, role: 0 };
}

const idOfName = Object.fromEntries(Object.entries(NODES).map(([id, n]) => [n.title.toLowerCase(), id]));
const nodeId = (name) => idOfName[name.toLowerCase()];

// Artifacts are produced and kept. Views are computed from artifacts when asked for and are kept nowhere;
// a step may read or show one, so they are named the same way, and are always there to be read.
const ARTS = {};
for (const folder of ["artifacts", "views"]) {
  if (!existsSync(join(mapDir, folder))) continue;
  for (const file of readdirSync(join(mapDir, folder)).filter((f) => f.endsWith(".md") && f !== "index.md").sort()) {
    const card = readCard(join(mapDir, folder, file));
    const view = folder === "views";
    ARTS[idOfPath(file)] = {
      title: card.front.title,
      what: (view ? "A view, kept nowhere. " : "") + card.front.description,
      purpose: paragraphs(card.sections.Purpose)[0] ?? "",
      note: paragraphs(card.sections["What it is"])[0] ?? "",
      by: (card.front.produced_by ?? []).map(idOfPath),
      readers: (card.front.read_by ?? []).map(idOfPath),
      view,
    };
  }
}

// The artifacts a piece of text names, longest title first so "Map change" is not read as "Map".
const artPatterns = Object.entries(ARTS)
  .sort((a, b) => b[1].title.length - a[1].title.length)
  .map(([id, a]) => [id, new RegExp(`\\b${a.title.replace(/y$/, "(?:y|ies)").replace(/[.*+?^${}()|[\]\\]/g, (c) => (c === "(" || c === ")" || c === "?" || c === ":" || c === "|" ? c : "\\" + c))}s?\\b`, "g")]);
function artsIn(text) {
  let rest = text;
  const found = [];
  for (const [id, re] of artPatterns) {
    if (re.test(rest)) found.push(id);
    rest = rest.replace(re, " ");
    re.lastIndex = 0;
  }
  return found;
}

const CONNS = tableRows(cope.sections.Connections).map(([id, from, to, carries]) => ({ id, from: nodeId(from), to: nodeId(to), carries: plain(carries), arts: artsIn(plain(carries)) }));

const STORIES = {};
for (const file of readdirSync(join(mapDir, "stories")).filter((f) => /^\d+-.*\.md$/.test(f)).sort()) {
  const card = readCard(join(mapDir, "stories", file));
  const n = file.slice(0, 2);
  STORIES["s" + Number(n)] = {
    n,
    file,
    title: card.front.title,
    what: card.front.description,
    starts: card.front.starts_with ?? [],
    steps: tableRows(card.sections.Steps).map(([, who, does, reads, makes, over, by, part]) => ({ inside: (part ?? "").split(",").map((s) => s.trim()).filter(Boolean), who, does: plain(does), reads: reads.split(",").map((s) => s.trim()).filter(Boolean), makes: makes.split(",").map((s) => s.trim()).filter(Boolean), conns: over.match(/C\d+/g) ?? [], by })),
    found: bullets(card.sections.Findings),
  };
}

const JOURNEYS = {};
for (const file of readdirSync(join(mapDir, "journeys")).filter((f) => /^\d+-.*\.md$/.test(f)).sort()) {
  const card = readCard(join(mapDir, "journeys", file));
  const n = file.slice(0, 2);
  JOURNEYS["j" + Number(n)] = {
    n,
    title: card.front.title,
    what: card.front.description,
    steps: tableRows(card.sections.Steps).map(([, does, sees, opens]) => [plain(does), plain(sees), [...opens.matchAll(/\/stories\/(\d+)-/g)].map((m) => "s" + Number(m[1]))]),
    found: bullets(card.sections.Findings),
  };
}

// ---------------------------------------------------------------------------------------------
// Walking the stories against the map

// Every card in the bundle is read, whether or not the page uses it, so that none can stop being OKF unnoticed.
(function everyCard(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) everyCard(p);
    else if (name.endsWith(".md") && name !== "index.md" && name !== "log.md") readCard(p);
  }
})(mapDir);
const problems = [...new Set(frontProblems)];
const notes = [];
const artIdOfTitle = Object.fromEntries(Object.entries(ARTS).map(([id, a]) => [a.title.toLowerCase(), id]));
const usedConns = new Set();
const usedArts = new Set();
const acted = new Set();

for (const c of CONNS) {
  if (!c.from || !c.to) problems.push(`Connection ${c.id} has an end that is not a part or an outside party.`);
}
for (const [id, a] of Object.entries(ARTS)) {
  for (const p of [...a.by, ...a.readers]) if (!NODES[p]) problems.push(`Artifact ${a.title} names "${p}", which is not a part or an outside party.`);
  if (!a.by.length) problems.push(`${a.title} names nobody who produces it. The user can be a producer.`);
  if (!a.readers.length) problems.push(`${a.title} names nobody who reads it.`);
}
for (const s of Object.values(STORIES)) {
  const have = new Set(s.starts.map((t) => t.toLowerCase()));
  s.steps.forEach((st, i) => {
    const at = `Story ${s.n} step ${i + 1}`;
    const who = nodeId(st.who);
    if (!who) return problems.push(`${at}: "${st.who}" is not a part or an outside party.`);
    acted.add(who);
    const nature = NODES[who].nature;
    if ((nature === "code" || nature === "storage") && st.by !== "code") problems.push(`${at}: ${st.who} is ${nature}, but the step is marked ${st.by}. Only an agent or the user decides.`);
    if ((nature === "agent" || nature === "person") && st.by !== "judgement") problems.push(`${at}: ${st.who} is ${nature === "person" ? "a person" : "an agent"}, but the step is marked ${st.by}.`);
    if (nature === "code" || nature === "storage") {
      const verb = /\b(decides?|approves?|chooses?|judges?|proposes?)\b/i.exec(st.does);
      if (verb) problems.push(`${at}: ${st.who} is ${nature} and "${verb[0]}" is a word for agents and the user.`);
    }
    for (const cid of st.conns) {
      const conn = CONNS.find((c) => c.id === cid);
      if (!conn) problems.push(`${at}: uses ${cid}, which is not a connection.`);
      else {
        usedConns.add(cid);
        if (conn.from !== who && conn.to !== who) problems.push(`${at}: ${st.who} uses ${cid}, which joins ${NODES[conn.from].title} and ${NODES[conn.to].title}.`);
      }
    }
    for (const title of st.reads) {
      const id = artIdOfTitle[title.toLowerCase()];
      if (!id) problems.push(`${at}: reads "${title}", which is not an artifact.`);
      else {
        usedArts.add(id);
        // Tools and guidance are kept in the Library and always there to be read. So is any view.
        const kept = ["tool", "guidance-unit"].includes(id) || ARTS[id].view;
        if (!kept && !have.has(title.toLowerCase())) problems.push(`${at}: reads ${title}, which no earlier step produced and the story does not start with.`);
      }
    }
    for (const title of st.makes) {
      const id = artIdOfTitle[title.toLowerCase()];
      if (!id) problems.push(`${at}: produces "${title}", which is not an artifact.`);
      else {
        usedArts.add(id);
        have.add(title.toLowerCase());
      }
    }
  });
}
// Resolving a part's steps to the parts inside it. A step that needs two parts is really two steps; one that fits none
// means a part is missing. Each connection that crosses the part's edge is made exact in its card: it ends on one part,
// and one that carried several kinds of thing is split. A step by a part that owns no piece of a connection it uses is
// a hand-off to the owner where the connection is whole, and a finding where it is split.
for (const [pid, sub] of Object.entries(SUB)) {
  const title = NODES[pid].title;
  const byTitle = Object.fromEntries(sub.parts.map((p) => [NODES[p].title.toLowerCase(), p]));
  sub.exact = tableRows(readCard(join(mapDir, `${pid}.md`)).sections["Connections made exact"] ?? []).map(([id, of, carries, part]) => {
    if (!byTitle[part.toLowerCase()]) problems.push(`${title}: ${id} ends on "${part}", which is not one of its parts.`);
    if (!CONNS.some((c) => c.id === of && (c.from === pid || c.to === pid))) problems.push(`${title}: ${id} makes ${of} exact, which is not one of its connections.`);
    return { id, of, carries, part: byTitle[part.toLowerCase()] };
  });
  const edge = {};
  const link = (a, b) => { if (a !== b) edge[a + ">" + b] = (edge[a + ">" + b] ?? 0) + 1; };
  sub.role = 0;
  for (const s of Object.values(STORIES)) {
    let prev = null;
    s.steps.forEach((st, i) => {
      st.parts = [];
      if (nodeId(st.who) !== pid) { prev = null; return; }
      sub.steps++;
      const at = `Story ${s.n} step ${i + 1}`;
      if (st.inside.length === 1 && st.inside[0].toLowerCase() === "every part") { sub.role++; return; }
      const ids = [];
      let unplaced = !st.inside.length;
      for (const name of st.inside) {
        if (name.toLowerCase() === "unplaced") unplaced = true;
        else if (byTitle[name.toLowerCase()]) ids.push(byTitle[name.toLowerCase()]);
        else problems.push(`${at}: "${name}" is not a part of the ${title}.`);
      }
      if (unplaced) sub.unplaced.push(`${at}: ${st.does}`);
      if (ids.length > 1) sub.split.push(`${at} needs ${ids.map((p) => NODES[p].title).join(" and ")}: ${st.does}`);
      st.parts = ids;
      for (const p of ids) NODES[p].steps++;
      for (let k = 1; k < ids.length; k++) link(ids[k - 1], ids[k]);
      if (prev && ids.length) link(prev, ids[0]);
      prev = ids.length ? ids[ids.length - 1] : null;
      // Only a step one part takes says clearly which part uses a connection.
      if (ids.length !== 1 || unplaced) return;
      for (const cid of st.conns) {
        const pieces = sub.exact.filter((r) => r.of === cid);
        if (!pieces.length) { sub.shared.push(`${at}: uses ${cid}, which is not made exact.`); continue; }
        if (pieces.some((r) => r.part === ids[0])) continue;
        const conn = CONNS.find((c) => c.id === cid);
        if (pieces.length === 1) { if (conn.from === pid) link(ids[0], pieces[0].part); else link(pieces[0].part, ids[0]); }
        else sub.shared.push(`${at}: the ${NODES[ids[0]].title} uses ${cid} and owns no piece of it: ${st.does}`);
      }
    });
  }
  sub.edges = Object.entries(edge).map(([k, n]) => ({ from: k.split(">")[0], to: k.split(">")[1], n }));
  sub.ports = {};
  for (const r of sub.exact) { sub.ports[r.of] ??= []; if (r.part && !sub.ports[r.of].includes(r.part)) sub.ports[r.of].push(r.part); }
  for (const c of CONNS.filter((c) => c.from === pid || c.to === pid)) if (!sub.exact.some((r) => r.of === c.id)) sub.shared.push(`${c.id}, ${NODES[c.from].title} to ${NODES[c.to].title}, is not made exact.`);
  notes.push(`Inside the ${title}: ${sub.steps} steps, of which ${sub.role} only record. ${sub.split.length} need more than one part, ${sub.unplaced.length} fit no part, and ${sub.shared.length} use a connection their part owns no piece of.`);
}

// The stories inside a part. The actors are its parts and the parties it touches. A hand-off that leaves the part names
// an exact connection, which must end on the part that uses it. Each story opens steps of the level above, and must
// start with what those steps read and end with what they produce.
const LOWER = {};
for (const [pid, sub] of Object.entries(SUB)) {
  const dir = join(mapDir, pid, "stories");
  if (!existsSync(dir)) continue;
  const title = NODES[pid].title;
  for (const file of readdirSync(dir).filter((f) => /^\d+-.*\.md$/.test(f)).sort()) {
    const card = readCard(join(dir, file));
    const n = title[0] + file.slice(0, 2);
    const have = new Set((card.front.starts_with ?? []).map((t) => t.toLowerCase()));
    const starts = new Set(have);
    const made = new Set();
    const steps = [];
    tableRows(card.sections.Steps).forEach(([, whoName, does, reads, makes, over, by], i) => {
      const at = `${title} story ${n} step ${i + 1}`;
      const who = nodeId(whoName);
      if (!who) return problems.push(`${at}: "${whoName}" is not a part of the ${title} or a party it touches.`);
      if (who === pid) problems.push(`${at}: the ${title} acts as a whole. Inside it, one of its parts must act.`);
      const nature = NODES[who].nature;
      if ((nature === "code" || nature === "storage") && by !== "code") problems.push(`${at}: ${whoName} is ${nature}, but the step is marked ${by}.`);
      if ((nature === "agent" || nature === "person") && by !== "judgement") problems.push(`${at}: ${whoName} is an agent or a person, but the step is marked ${by}.`);
      if (nature === "code" || nature === "storage") {
        const verb = /\b(decides?|approves?|chooses?|judges?|proposes?)\b/i.exec(does);
        if (verb) problems.push(`${at}: ${whoName} is ${nature} and "${verb[0]}" is a word for agents and the user.`);
      }
      const exact = over.match(/C\d+[a-z]?/g) ?? [];
      const macro = [];
      for (const id of exact) {
        const r = sub.exact.find((x) => x.id === id);
        if (!r) { problems.push(`${at}: uses ${id}, which is not one of the ${title}'s exact connections.`); continue; }
        const conn = CONNS.find((c) => c.id === r.of);
        const far = conn.from === pid ? conn.to : conn.from;
        if (who !== r.part && who !== far) problems.push(`${at}: ${whoName} uses ${id}, which joins the ${NODES[r.part].title} and ${NODES[far].title}.`);
        if (!macro.includes(r.of)) macro.push(r.of);
      }
      for (const t of reads.split(",").map((s) => s.trim()).filter(Boolean)) {
        const id = artIdOfTitle[t.toLowerCase()];
        if (!id) problems.push(`${at}: reads "${t}", which is not an artifact.`);
        else if (!(["tool", "guidance-unit"].includes(id) || ARTS[id].view) && !have.has(t.toLowerCase())) problems.push(`${at}: reads ${t}, which no earlier step produced and the story does not start with.`);
      }
      for (const t of makes.split(",").map((s) => s.trim()).filter(Boolean)) {
        if (!artIdOfTitle[t.toLowerCase()]) problems.push(`${at}: produces "${t}", which is not an artifact.`);
        else { have.add(t.toLowerCase()); made.add(t.toLowerCase()); }
      }
      steps.push([who, plain(does), macro, sub.parts.includes(who) ? [who] : [], exact, []]);
    });
    const opened = [];
    for (const o of card.front.opens ?? []) {
      const [sn, k] = String(o).split("-");
      const above = STORIES["s" + Number(sn)];
      const step = above?.steps[Number(k) - 1];
      if (!step || nodeId(step.who) !== pid) { problems.push(`${title} story ${n} opens story ${sn} step ${k}, which is not a step the ${title} takes.`); continue; }
      for (const t of step.reads) {
        const id = artIdOfTitle[t.toLowerCase()];
        if (id && !(["tool", "guidance-unit"].includes(id) || ARTS[id].view) && !starts.has(t.toLowerCase())) problems.push(`${title} story ${n} opens story ${sn} step ${k}, which reads ${t}, and does not start with it.`);
      }
      for (const t of step.makes) if (!made.has(t.toLowerCase())) problems.push(`${title} story ${n} opens story ${sn} step ${k}, which produces ${t}, and never produces it.`);
      (step.opened ??= []).push(n);
      opened.push(`${above.n} ${above.title}, step ${k}`);
    }
    if (!opened.length) notes.push(`${title} story ${n} opens no step of the level above.`);
    LOWER[pid + file.slice(0, 2)] = { n, title: card.front.title, what: card.front.description, steps, found: bullets(card.sections.Findings), level: pid, opens: opened };
  }
  const starters = Object.values(STORIES).flatMap((s) => s.steps.filter((st) => nodeId(st.who) === pid && st.makes.some((m) => m.toLowerCase() === "scoped task")));
  const unopened = starters.filter((st) => !(st.opened ?? []).length).length;
  notes.push(`Inside the ${title}: ${Object.keys(LOWER).length} stories. Of the ${starters.length} steps above that start a Runner, ${starters.length - unopened} open into one.`);
}

for (const jn of Object.values(JOURNEYS)) {
  jn.steps.forEach((st, i) => {
    if (!st[2].length) notes.push(`Journey ${jn.n} step ${i + 1} opens into no story yet: ${st[0]}.`);
    for (const sid of st[2]) if (!STORIES[sid]) problems.push(`Journey ${jn.n} step ${i + 1} opens a story that does not exist.`);
  });
}
for (const c of CONNS) if (!usedConns.has(c.id)) notes.push(`No story uses connection ${c.id} (${NODES[c.from].title} to ${NODES[c.to].title}).`);
for (const [id, a] of Object.entries(ARTS)) if (!usedArts.has(id)) notes.push(`No story reads or produces the artifact ${a.title}.`);
for (const id of partIds) if (!acted.has(id)) notes.push(`No story has a step by the ${NODES[id].title}.`);

// ---------------------------------------------------------------------------------------------
// The page

const stepCount = Object.values(STORIES).reduce((n, s) => n + s.steps.length, 0);
const DATA = {
  NODES,
  CONNS,
  ARTS,
  STORIES: Object.fromEntries(Object.entries(STORIES).map(([id, s]) => [id, { n: s.n, title: s.title, what: s.what, steps: s.steps.map((st) => [nodeId(st.who) ?? "cope", st.does, st.conns.filter((c) => CONNS.some((x) => x.id === c)), st.parts ?? [], [], st.opened ?? []]), found: s.found }])),
  SUB,
  LOWER_COUNT: Object.keys(LOWER).length,
  JOURNEYS,
  PROBLEMS: problems,
  NOTES: notes,
  COUNTS: { parts: partIds.length, outside: Object.values(NODES).filter((n) => n.outside).length, conns: CONNS.length, arts: Object.values(ARTS).filter((a) => !a.view).length, views: Object.values(ARTS).filter((a) => a.view).length, stories: Object.keys(STORIES).length, steps: stepCount, journeys: Object.keys(JOURNEYS).length },
};
Object.assign(DATA.STORIES, LOWER);
const template = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "template.html"), "utf8");
writeFileSync(outFile, template.replace("/*DATA*/null", () => JSON.stringify(DATA)));

console.log(`${DATA.COUNTS.parts} parts, ${DATA.COUNTS.outside} outside parties, ${CONNS.length} connections, ${DATA.COUNTS.arts} artifacts, ${DATA.COUNTS.views} views, ${DATA.COUNTS.stories} stories (${stepCount} steps), ${DATA.COUNTS.journeys} journeys`);
console.log(problems.length ? `PROBLEMS (${problems.length}):\n- ${problems.join("\n- ")}` : "Every story walks: no problems.");
if (notes.length) console.log(`Notes (${notes.length}):\n- ${notes.join("\n- ")}`);
process.exit(problems.length ? 1 : 0);
