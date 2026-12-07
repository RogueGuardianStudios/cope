// Writes the index.md of every folder of an OKF bundle, from the cards' own titles and descriptions.
//
//   node tools/okf/index.mjs <bundle folder>
//
// An index lists what a folder holds so a reader can see what is there before opening anything (OKF 0.2, section 8).
// It has no front matter, except that the one at the bundle's root says which version of OKF the bundle follows.
// Indexes are written by this tool and never by hand: what a folder is for goes in a card, not in its index.
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2];
if (!root) {
  console.error("usage: node index.mjs <bundle folder>");
  process.exit(2);
}

function front(file) {
  const text = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
  const out = {};
  if (!text.startsWith("---\n")) return out;
  for (const line of text.slice(4, text.indexOf("\n---\n", 4)).split("\n")) {
    const at = line.indexOf(":");
    if (at < 0) continue;
    const value = line.slice(at + 1).trim();
    out[line.slice(0, at).trim()] = value.startsWith('"') ? JSON.parse(value) : value;
  }
  return out;
}

let written = 0;
function index(dir, isRoot) {
  const names = readdirSync(dir).sort();
  const cards = names.filter((n) => n.endsWith(".md") && n !== "index.md" && n !== "log.md");
  const folders = names.filter((n) => statSync(join(dir, n)).isDirectory());
  const counts = Object.fromEntries(folders.map((f) => [f, index(join(dir, f), false)]));
  const groups = {};
  for (const name of cards) {
    const f = front(join(dir, name));
    (groups[f.type ?? "Card"] ??= []).push(`* [${f.title ?? name.replace(/\.md$/, "")}](${name}) - ${f.description ?? ""}`.trimEnd());
  }
  const lines = isRoot ? ["---", 'okf_version: "0.2"', "---", ""] : [];
  for (const [type, entries] of Object.entries(groups)) lines.push(`# ${type}`, "", ...entries, "");
  if (folders.length) lines.push("# Folders", "", ...folders.map((f) => `* [${f}](${f}/) - ${counts[f]} cards`), "");
  writeFileSync(join(dir, "index.md"), lines.join("\n"));
  written++;
  return cards.length + Object.values(counts).reduce((a, b) => a + b, 0);
}
const total = index(root, true);
console.log(`wrote ${written} indexes over ${total} cards`);
