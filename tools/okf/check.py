"""Checks a folder against the conformance rules of OKF 0.2, with a real YAML parser.

    python tools/okf/check.py <bundle folder>

Needs Python 3 and PyYAML. It is a second opinion beside the build tool's own check, which reads front matter
with a small reader of its own: this one reads it the way any other OKF tool would.

It checks section 11 of the spec: every card has front matter that parses, every card has a type, and an
index has no front matter except the version at the bundle's root. It also checks the conventions this
project follows: a status that is one of the three OKF names, and links that stay inside the bundle.
Exits 1 when it finds a problem.
"""
import os
import re
import sys

import yaml

root = sys.argv[1]
problems = []
cards = 0
types = {}
for folder, _, names in os.walk(root):
    for name in names:
        if not name.endswith(".md"):
            continue
        path = os.path.join(folder, name)
        rel = os.path.relpath(path, root).replace("\\", "/")
        text = open(path, encoding="utf-8").read().replace("\r\n", "\n")
        block = re.match(r"---\n(.*?)\n---\n", text, re.S)
        if name in ("index.md", "log.md"):
            if block and not (rel == "index.md" and list((yaml.safe_load(block.group(1)) or {}).keys()) == ["okf_version"]):
                problems.append(f"{rel}: an index has no front matter, except the version at the bundle's root")
            if name == "index.md":
                body = text[block.end():] if block else text
                for line in body.splitlines():
                    if line.strip() and not line.startswith("# ") and not re.match(r"\* \[[^\]]+\]\([^)]+\)", line):
                        problems.append(f"{rel}: a line of an index is a heading or an entry, not: {line[:60]}")
                        break
            continue
        cards += 1
        if not block:
            problems.append(f"{rel}: no front matter")
            continue
        try:
            front = yaml.safe_load(block.group(1))
            if not isinstance(front, dict):
                raise ValueError("it is not a set of keys")
        except Exception as error:
            problems.append(f"{rel}: front matter does not parse: {str(error).splitlines()[0][:80]}")
            continue
        if not front.get("type"):
            problems.append(f"{rel}: no type")
        else:
            types[front["type"]] = types.get(front["type"], 0) + 1
        if "status" in front and front["status"] not in ("draft", "stable", "deprecated"):
            problems.append(f"{rel}: status is {front['status']!r}, which is not draft, stable or deprecated")
        if "generated" in front and not (isinstance(front["generated"], dict) and front["generated"].get("by")):
            problems.append(f"{rel}: generated does not say by whom")
        for target in re.findall(r"\]\((/[^)#]*)", text):
            if not os.path.exists(os.path.join(root, target.lstrip("/"))):
                problems.append(f"{rel}: links to {target}, which is not in the bundle")
                break

print(f"{cards} cards: " + ", ".join(f"{n} {t}" for t, n in sorted(types.items())))
if problems:
    print(f"PROBLEMS ({len(problems)}):")
    for p in problems:
        print("- " + p)
    sys.exit(1)
print("Conforms to OKF 0.2.")
