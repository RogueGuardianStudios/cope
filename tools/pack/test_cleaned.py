# Checks that the repository is cleaned of the author's name and folders, as it stands in the working copy, before
# anything is committed; and checks the script that tries the map page's build, tools/map-page/try-build.mjs.
#
# This file holds no form, and a failure names places and counts, never a form. The times and the hash below were read from the cards before the cleaning.
# It needs git, and Node for the tests of the script.
#
#   python -B tools/pack/test_cleaned.py
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TOP = os.path.dirname(os.path.dirname(HERE))
PACK = os.path.join(HERE, "pack.py")
THE_LIST = os.path.join(HERE, "forms.txt")
BUILD = os.path.join(TOP, "tools", "map-page", "build.mjs")
TRY_BUILD = os.path.join(TOP, "tools", "map-page", "try-build.mjs")

SERVER_FILE = "plugin/.mcp.json"
RECORD_CARD = "map/grillings/2026-11-24-installing-cope-from-one-folder.md"

# The eleven cards the author agreed, each with the time its mark had before the cleaning.
MARKED = {
    "map/gate/specs/01-starting-a-confined-runner.md": "2026-11-20T00:00:00Z",
    "map/gate/specs/02-the-gate-outlives-the-seat.md": "2026-11-20T13:50:49Z",
    "map/gate/specs/03-decision-tickets.md": "2026-11-23T04:26:20Z",
    "map/gate/specs/04-grilling.md": "2026-11-23T04:26:20Z",
    "map/gate/specs/05-charting.md": "2026-11-23T21:15:00Z",
    "map/runner/agent-profile.md": "2026-11-22T00:00:00Z",
    "map/runner/context.md": "2026-11-22T00:00:00Z",
    "map/runner/limits.md": "2026-11-22T00:00:00Z",
    "map/runner/return.md": "2026-11-22T00:00:00Z",
    "map/runner/starting-state.md": "2026-11-22T00:00:00Z",
    "map/runner/task.md": "2026-11-22T00:00:00Z",
}

# The lines of the record card that quote the user: the block quotes, and the tables that have a column 'The user's
# words'. There were 23 before the cleaning, and this is the SHA-256 of them, joined by a line feed, as UTF-8.
QUOTED_LINES = 23
QUOTED_HASH = "a775ed230b24e16012eb5552a912c4b2dbc25df63e61370e06339444686bd87c"


def whole(path):
    return os.path.join(TOP, *path.split("/"))


def lines_of(path):
    with open(whole(path), encoding="utf-8", newline="") as f:
        return f.read().split("\n")


def marks_of(path):
    """The 'verified' marks in the card's front matter: the lines, whole."""
    lines = lines_of(path)
    if not lines or lines[0].strip() != "---":
        return []
    out = []
    for line in lines[1:]:
        if line.strip() == "---":
            break
        if line.startswith("verified:"):
            out.append(line.rstrip("\r"))
    return out


def cards():
    """Every card of the map, as a path from the top of the repository with forward slashes."""
    out = []
    for folder, _, names in os.walk(whole("map")):
        for name in names:
            if name.endswith(".md"):
                out.append(os.path.relpath(os.path.join(folder, name), TOP).replace(os.sep, "/"))
    return sorted(out)


def quoted_lines(path):
    lines = lines_of(path)
    out, i = [], 0
    while i < len(lines):
        if lines[i].startswith(">"):
            out.append(lines[i])
            i += 1
        elif lines[i].startswith("|"):
            end = i
            while end < len(lines) and lines[end].startswith("|"):
                end += 1
            if "The user's words" in lines[i]:
                out += lines[i:end]
            i = end
        else:
            i += 1
    return out


def git(*args):
    return subprocess.run(["git", "-C", TOP, *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE)


class TheWholeSearch(unittest.TestCase):
    def test_the_whole_search_new_files_among_them_ends_with_0_and_names_nothing(self):
        done = subprocess.run([sys.executable, "-B", PACK, "--search-only", "--with-new-files"],
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        named = len(done.stdout.decode("utf-8", "replace").splitlines())
        self.assertEqual((done.returncode, named), (0, 0), "the code the search ended with, and how many lines it named")


class TheMarks(unittest.TestCase):
    def test_every_mark_by_a_person_reads_author_or_user_and_no_other(self):
        seen = 0
        for card in cards():
            for mark in marks_of(card):
                by = re.search(r"\bby:\s*([^,}]*)", mark)
                if by is None or not by.group(1).strip().startswith("human:"):
                    continue
                seen += 1
                self.assertTrue(by.group(1).strip() in ("human:author", "human:user"),
                                card + ": its mark names a person otherwise")
        self.assertGreaterEqual(seen, len(MARKED), "the marks were not read")

    def test_each_of_the_eleven_cards_reads_author_with_the_time_it_had(self):
        self.assertEqual(len(MARKED), 11)
        for card, time in MARKED.items():
            self.assertTrue(marks_of(card) == [f"verified: {{ by: human:author, at: {time} }}"],
                            card + ": its mark is not 'human:author' with the time it had")


class TheRecordCard(unittest.TestCase):
    def test_the_lines_that_quote_the_user_have_the_hash_they_had(self):
        quoted = quoted_lines(RECORD_CARD)
        self.assertEqual(len(quoted), QUOTED_LINES)
        self.assertEqual(hashlib.sha256("\n".join(quoted).encode("utf-8")).hexdigest(), QUOTED_HASH)

    def test_the_licence_notices_name_stays(self):
        # The two names are read from the list, so that this file holds neither.
        names = {}
        with open(THE_LIST, encoding="utf-8-sig") as f:
            for line in f.read().split("\n"):
                kind, colon, form = line.partition(":")
                if colon and not line.lstrip().startswith("#"):
                    names.setdefault(kind.strip(), form.strip())
        both = re.compile(r"(?i)(?<![^\W_])" + re.escape(names["first-name"]) + " "
                          + re.escape(names["licensor-surname"]) + r"(?![^\W_])")
        self.assertEqual(len([line for line in lines_of(RECORD_CARD) if both.search(line)]), 1,
                         "the record card is to name the licensor on one line")


class ThePluginsServerFile(unittest.TestCase):
    def test_gitignore_holds_its_line(self):
        self.assertIn(SERVER_FILE, [line.rstrip("\r") for line in lines_of(".gitignore")])

    def test_git_ignores_it(self):
        self.assertEqual(git("check-ignore", "--no-index", SERVER_FILE).returncode, 0)

    def test_it_is_not_in_the_working_copy_while_git_still_holds_it(self):
        held = git("ls-files", "--error-unmatch", "--", SERVER_FILE).returncode == 0
        self.assertFalse(os.path.exists(whole(SERVER_FILE)) and held,
                         "the file is in the working copy and git still holds it")


class TryingTheMapPagesBuild(unittest.TestCase):
    """'node tools/map-page/try-build.mjs <map folder>', run as a program with a made-up temp folder of its own."""

    @classmethod
    def setUpClass(cls):
        cls.node = shutil.which("node")
        if cls.node is None:
            raise AssertionError("Node is not on the PATH, and the script that tries the map page's build needs it")

    def setUp(self):
        self.made = tempfile.mkdtemp(prefix="cope-test-cleaned-")
        self.addCleanup(shutil.rmtree, self.made, ignore_errors=True)
        self.temp = os.path.join(self.made, "temp")
        os.mkdir(self.temp)

    def try_build(self, map_folder, temp=None, path=None):
        temp = self.temp if temp is None else temp
        env = dict(os.environ, TEMP=temp, TMP=temp, TMPDIR=temp)
        if path is not None:
            env = {name: value for name, value in env.items() if name.upper() != "PATH"}
            env["PATH"] = path
        return subprocess.run([self.node, TRY_BUILD, map_folder], cwd=TOP, env=env,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def test_on_the_map_it_ends_with_0_and_prints_what_the_build_prints(self):
        page = os.path.join(self.made, "page.html")
        build = subprocess.run([self.node, BUILD, "map", page], cwd=TOP, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(build.returncode, 0, "the build itself, run by this test")
        self.assertIn(b"Every story walks: no problems.", build.stdout)
        tried = self.try_build("map")
        self.assertEqual(tried.returncode, 0)
        self.assertEqual((tried.stdout, tried.stderr), (build.stdout, build.stderr))

    def test_it_runs_the_build_with_the_same_node_and_looks_for_no_other(self):
        # Node is started by its full path, and the PATH it is given holds no program at all.
        tried = self.try_build("map", path=self.temp)
        self.assertEqual(tried.returncode, 0, tried.stderr.decode("utf-8", "replace"))
        self.assertIn(b"Every story walks: no problems.", tried.stdout)

    def test_it_works_under_the_systems_temp_folder_and_leaves_nothing_there(self):
        self.assertEqual(self.try_build("map").returncode, 0)
        self.assertEqual(os.listdir(self.temp), [])
        # Where the system's temp folder cannot be written in, there is nowhere to make its folder: it does not end
        # with 0, and so the page is not written anywhere else.
        missing = os.path.join(self.made, "no-such-folder")
        self.assertNotEqual(self.try_build("map", temp=missing).returncode, 0)
        self.assertFalse(os.path.exists(missing))

    def test_it_writes_nothing_in_the_repository(self):
        before = git("status", "--porcelain", "--untracked-files=all", "--ignored", "--", "map", "tools")
        self.assertEqual(before.returncode, 0)
        self.assertEqual(self.try_build("map").returncode, 0)
        after = git("status", "--porcelain", "--untracked-files=all", "--ignored", "--", "map", "tools")
        self.assertEqual(after.stdout, before.stdout)
        self.assertFalse(any(name.endswith(".html") for name in os.listdir(TOP)))

    def test_it_ends_with_the_builds_code_where_the_build_fails_and_still_removes_its_folder(self):
        # A made-up map that holds no card: the build stops on the first card it looks for, and Node ends with 1.
        empty = os.path.join(self.made, "an empty map")
        os.mkdir(empty)
        tried = self.try_build(empty)
        self.assertEqual(tried.returncode, 1)
        self.assertIn(b"build.mjs", tried.stderr)
        self.assertIn(b"ENOENT", tried.stderr)
        self.assertEqual(os.listdir(self.temp), [])

    def test_with_no_map_folder_it_ends_with_2_and_makes_no_folder(self):
        env = dict(os.environ, TEMP=self.temp, TMP=self.temp, TMPDIR=self.temp)
        done = subprocess.run([self.node, TRY_BUILD], cwd=TOP, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(done.returncode, 2)
        self.assertEqual(os.listdir(self.temp), [])


if __name__ == "__main__":
    unittest.main()
