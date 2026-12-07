# Checks the card the trial of the install is written down on, map/gate/specs/06-installing-cope-from-one-folder-the-trial.md,
# as far as it is built: the card is there, the index of its folder links to it, and it holds one line for each thing
# the trial is to show, each with a mark and a place for what was seen.
#
# It does not ask that anything was seen. The trial is a person's, by hand, and the test holds as well after the trial
# has been written down on the card as before it. The phrases below are what the spec's behaviours 1, 12 and 15 name,
# what the journey's fifth step names, and what the build of the install showed is for the trial alone. A line of the
# card is found by all the phrases of one thing standing in the cells that say the thing: the cells before the mark.
# Which cell is the mark is read from the table's own heading, 'Mark'. What a person writes after the mark, in the
# place for what was seen, is never read for a phrase or for a mark.
#
# The last part holds the card against the real thing: the words of the report it names are read from the install's
# own code, the commands it gives from the README, the plugin's and the marketplace's names from their own files.
#
#   python -B tools/pack/test_trial_card.py
import json
import os
import re
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TOP = os.path.dirname(os.path.dirname(HERE))

CARD_NAME = "06-installing-cope-from-one-folder-the-trial.md"
CARD = os.path.join(TOP, "map", "gate", "specs", CARD_NAME)
INDEX = os.path.join(TOP, "map", "gate", "specs", "index.md")
JOURNEY = os.path.join(TOP, "map", "journeys", "10-installing-cope-on-a-machine.md")

NOT_YET = "not yet seen"
SEEN = "seen"
NOT_SHOWN = "The installer is built, not yet shown."
NOTHING_SEEN = "Nothing on it has been seen yet."

# What whoever made the zip writes on the card before it is handed over.
THE_MAKER = [
    ("the repository's own result of 'cargo test', written by whoever made the zip",
     ["Whoever made the zip", "cargo test", "its last lines"]),
]

# What the card says of the machine (behaviour 15's Check), and whether Rust is on it, looked at before step 1.
THE_MACHINE = [
    ("the Windows version", ["The Windows version", "winver", "Write both"]),
    ("how Claude Code was installed", ["How Claude Code was installed", "which way Claude Code was put there", "not there yet"]),
    ("whether Rust is on the machine, looked at before step 1",
     ["cargo --version", "rustc --version", "is not recognized", "only this Windows account is new"]),
    ("what the README did not say", ["the README did not say", "write it here", "at the end of the trial"]),
]

# The steps of behaviour 15's Value, in the order the card is to hold them and in the order they are done: the two
# folders are listed before the yes in one step and listed again and compared after it in another. After the last of
# them comes the journey's fifth step: the program put back, and the install asked again.
THE_STEPS = [
    ("the zip unpacked", ["Unpack the zip"]),
    ("the five programs there", ["the five programs"]),
    ("the folder opened, Claude saying it is COPE and not installed, and asking",
     ["Open the folder in Claude Code", "open a terminal in the COPE folder", "this is COPE", "not installed", "asks",
      'write your home folder as "the home folder"', "no whole path"]),
    ("the '.claude' and '.cope' folders listed into a file before the yes",
     [".claude", ".cope", "the first list", "before the yes", "defaults.json", "cope.md"]),
    ("on yes the report 'installed' with nothing missing, the Gate tried, and what to do next",
     ["Say yes", "installed", "nothing missing", "the Gate was tried", "what to do next",
      'write your home folder as "the home folder"', "no whole path"]),
    ("the '.claude' and '.cope' folders listed again after the yes, and the two lists compared",
     [".claude", ".cope", "the second list", "after the yes", "compare the two lists", "known_marketplaces.json",
      "on one line", "Write no whole path", "a line that holds", "three dots", "make the window wider", "Ctrl+F"]),
    ("'claude plugin list --json' showing 'cope' enabled at user scope",
     ["claude plugin list --json", "enabled", "user scope"]),
    ("'/cope' in a new session in an empty folder seating the Orc, which says the folder is a new project",
     ["/cope", "a new session", "an empty folder", "a new project",
      "Note whether Claude Code asks your leave to read a file, and what you answered"]),
    ("a goal given and the folder set up with its settings and its one card",
     ["a goal", "its settings", "its one card"]),
    ("one change to that card kept", ["one change to that card", "kept"]),
    ("the page opening and listing the project", ["the page", "COPE's own page", "lists the project"]),
    ("once more with one program taken away first: the report names it and nothing is written",
     ["one program taken away", "not Claude Code itself", "where.exe", "administrator", "dates and times",
      "names it", "nothing is written", "Python was not found", "WindowsApps", "Write no whole path"]),
    ("the program put back and the install asked again: the same report, now with nothing missing",
     ["Put the program back", "The same report", "now with nothing missing"]),
]

# What the build of the install showed only the trial can show.
THE_TRIAL_ALONE = [
    ("'/cope' reads COPE's command text, which is outside the project, and whether Claude Code asks leave for that",
     ["COPE's command text", "outside the project", "asks your leave"]),
    ("the plugin listed at user scope with 'readFromFolder' naming the plugin folder inside the COPE folder",
     ["readFromFolder", "the plugin folder inside the COPE folder", "on one line", "the home folder",
      'written as "the COPE folder"']),
    ("a session started after the install has the Gate's tools",
     ["Open the folder of step 8 in Claude Code again", "a new session", "started after the install", "/mcp",
      "the Gate's tools"]),
]

# The half of behaviour 12 only the trial shows, and behaviour 10's 'on a machine that has never had Rust'.
THE_REST = [
    ("the folder moved, every session closed first, the install run again, 'claude plugin list --json' and one '/cope' in a new empty folder",
     ["Move the COPE folder", "Close every Claude Code session first", "claude plugin list --json", "/cope",
      "a new empty folder", "moved from"]),
    ("the Gate started on a machine that has never had Rust", ["The Gate started", "never had Rust"]),
]

# The once-per-release checks of behaviour 1, done by hand in the unpacked folder.
BY_HAND = [
    ("'claude plugin validate <folder>'", ["claude plugin validate"]),
    ("'cargo build --release' and the built Gate's 'version'",
     ["cargo build --release", "target\\release\\cope-gate.exe", "inside the `gate` folder", "version"]),
    ("'cargo test' with its result beside the repository's own",
     ["In the same `gate` folder", "cargo test", "the repository's own"]),
]

THINGS = THE_MAKER + THE_MACHINE + THE_STEPS + THE_TRIAL_ALONE + THE_REST + BY_HAND


def cells_of(line):
    """The cells of one line of a table, each without the spaces around it."""
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


MARK = "Mark"


def rows_of(lines):
    """The lines of every table that has a column headed 'Mark', each as (the number of the line, what says the thing,
    the mark, what was seen, how many lines of writing follow it that are no line of a table). What says the thing is
    the cells before the mark; what was seen is whatever stands after it, and is None where the line has no place
    after the mark. A table ends at the next heading and not before: an answer written over several lines leaves
    lines that do not begin with a stroke, and the rows after them are still rows of the table."""
    out, mark_at = [], None
    for n, line in enumerate(lines):
        if line.lstrip().startswith("#"):
            mark_at = None
            continue
        if not line.lstrip().startswith("|"):
            if mark_at is not None and out and line.strip():
                out[-1] = out[-1][:4] + (out[-1][4] + 1,)
            continue
        cells = cells_of(line)
        if MARK in cells:
            mark_at = cells.index(MARK)
            continue
        if mark_at is None or all(set(cell) <= set("-: ") for cell in cells):
            continue
        mark = cells[mark_at] if len(cells) > mark_at else ""
        was_seen = " | ".join(cells[mark_at + 1:]).strip() if len(cells) > mark_at + 1 else None
        out.append((n, " | ".join(cells[:mark_at]), mark, was_seen, 0))
    return out


def lines_holding(lines, phrases):
    """The rows that hold every one of the phrases in the cells that say the thing."""
    return [row for row in rows_of(lines) if all(phrase in row[1] for phrase in phrases)]


def description_of(card):
    """The card's description, from its front matter; empty where it has none."""
    front = re.match(r"---\n(.*?)\n---\n", card.replace("\r\n", "\n"), re.S)
    found = re.search(r'(?m)^description:\s*"(.*)"\s*$', front.group(1)) if front else None
    return found.group(1) if found else ""


def faults(card, index):
    """Everything in which the card's text, or the index's, is not what was to be built. Empty where it is built."""
    out = []
    card = card.replace("\r\n", "\n")
    if "](" + CARD_NAME + ")" not in index:
        out.append("the index of the folder does not link to the card")
    front = re.match(r"---\n(.*?)\n---\n", card, re.S)
    if front is None or re.search(r"(?m)^type:\s*Note\s*$", front.group(1)) is None:
        out.append("the card is not of type Note")
    lines = (card[front.end():] if front else card).split("\n")

    found, any_not_yet, any_seen = {}, False, False
    for name, phrases in THINGS:
        at = lines_holding(lines, phrases)
        if len(at) != 1:
            out.append(f"{name}: {len(at)} lines hold it, and one is to")
            continue
        n, _, mark, was_seen, over = at[0]
        if n in found.values():
            out.append(f"{name}: its line is the line of another thing")
            continue
        found[name] = n
        if over:
            out.append(f"{name}: what was seen is written over more than one line, and is to be on one line")
            continue
        if mark not in (NOT_YET, SEEN):
            out.append(f"{name}: its line carries no mark, and is to carry one, '{NOT_YET}' or '{SEEN}'")
            continue
        if was_seen is None:
            out.append(f"{name}: its line has no place after the mark for what was seen")
            continue
        if mark == NOT_YET:
            any_not_yet = True
        else:
            any_seen = True
            if not was_seen:
                out.append(f"{name}: its line is marked '{SEEN}' and nothing is written of what was seen")
        if was_seen:
            any_seen = True

    steps = [found[name] for name, _ in THE_STEPS if name in found]
    if steps != sorted(steps):
        out.append("the steps of the trial are not in the order of the spec")

    said = any(NOT_SHOWN in line and not line.lstrip().startswith("|") for line in lines)
    if any_not_yet and not said:
        out.append(f"a line reads '{NOT_YET}' and the card does not say '{NOT_SHOWN}'")
    if any_seen and NOTHING_SEEN in description_of(card):
        out.append(f"the card's description says '{NOTHING_SEEN}' and a line is marked '{SEEN}' or holds what was seen")
    return out


def read(path):
    with open(path, encoding="utf-8", newline="") as f:
        return f.read()


class TheCardAsItStands(unittest.TestCase):
    def test_the_card_is_there(self):
        self.assertTrue(os.path.isfile(CARD), "the card of the trial is not in the map")

    def test_the_card_and_the_index_are_as_built(self):
        self.assertTrue(os.path.isfile(CARD), "the card of the trial is not in the map")
        self.assertEqual(faults(read(CARD), read(INDEX)), [])

    def test_the_index_line_holds_the_cards_description(self):
        description = description_of(read(CARD))
        self.assertTrue(len(description) > 40, "the card has a description")
        line = [l for l in read(INDEX).replace("\r\n", "\n").split("\n") if "](" + CARD_NAME + ")" in l]
        self.assertEqual(len(line), 1)
        self.assertIn(description, line[0], "the index was not written again after the card was changed")

    def test_while_the_description_says_nothing_has_been_seen_no_line_is_marked_seen_and_nothing_is_written(self):
        card = read(CARD).replace("\r\n", "\n")
        if NOTHING_SEEN not in description_of(card):
            self.skipTest("the card's description no longer says that nothing has been seen")
        rows = rows_of(card.split("\n"))
        self.assertEqual(len(rows), len(THINGS), "every line of a table with a mark is the line of one thing")
        for _, thing, mark, was_seen, _ in rows:
            self.assertEqual((mark, was_seen), (NOT_YET, ""), thing[:60])
        self.assertNotIn("| seen |", card)


class TheReadingOfACard(unittest.TestCase):
    """The same reading, on made-up cards, so that it is seen to fail where a card is not built."""

    INDEX = "# Note\n\n* [The trial](" + CARD_NAME + ") - A made-up line.\n"

    def card(self, mark=NOT_YET, said=True, without=None, things=None, description="A made-up card."):
        lines = ["---", "type: Note", 'title: "A made-up card"', 'description: "' + description + '"', "---", ""]
        if said:
            lines += ["**" + NOT_SHOWN + "**", ""]
        lines += ["| What you do | Mark | What was seen |", "|---|---|---|"]
        for name, phrases in (THINGS if things is None else things):
            if name != without:
                lines.append("| " + ", ".join(phrases) + " | " + mark + " | |")
        return "\n".join(lines) + "\n"

    def written_down(self):
        return self.card(mark=SEEN, said=False).replace("| seen | |", "| seen | Seen on the day, as the step says. |")

    def test_there_are_twenty_six_things_and_thirteen_of_them_are_the_steps(self):
        self.assertEqual((len(THINGS), len(THE_MAKER), len(THE_MACHINE), len(THE_STEPS), len(THE_TRIAL_ALONE), len(THE_REST), len(BY_HAND)),
                         (26, 1, 4, 13, 3, 2, 3))
        self.assertEqual(len({name for name, _ in THINGS}), 26)

    def test_a_card_with_every_line_not_yet_seen_and_saying_so_has_no_fault(self):
        self.assertEqual(faults(self.card(), self.INDEX), [])
        self.assertEqual(faults(self.card(description="A made-up card. " + NOTHING_SEEN), self.INDEX), [])

    def test_it_holds_when_the_trial_has_been_written_down(self):
        self.assertEqual(faults(self.written_down(), self.INDEX), [])

    def test_each_thing_left_out_is_named(self):
        for name, _ in THINGS:
            self.assertEqual(faults(self.card(without=name), self.INDEX), [name + ": 0 lines hold it, and one is to"])

    def test_a_thing_on_two_lines_is_named(self):
        card = self.card() + "| " + ", ".join(THE_MACHINE[0][1]) + " | not yet seen | |\n"
        self.assertEqual(faults(card, self.INDEX), [THE_MACHINE[0][0] + ": 2 lines hold it, and one is to"])

    def test_a_phrase_written_in_another_lines_answer_does_not_make_two_lines_hold_a_thing(self):
        # A person writes the phrases of two other things into the place for what was seen of the first line.
        answer = ", ".join(BY_HAND[0][1] + THE_STEPS[1][1])
        card = self.written_down().replace("| seen | Seen on the day, as the step says. |", "| seen | I ran " + answer + " |", 1)
        self.assertIn(answer, card)
        self.assertEqual(faults(card, self.INDEX), [])
        # Written into a cell that says the thing, the same words do make two lines hold it.
        said_twice = self.card() + "| Another line: " + ", ".join(BY_HAND[0][1]) + " | not yet seen | |\n"
        self.assertEqual(faults(said_twice, self.INDEX), [BY_HAND[0][0] + ": 2 lines hold it, and one is to"])

    def test_the_word_seen_written_as_what_was_seen_is_not_a_second_mark(self):
        card = self.written_down().replace("| seen | Seen on the day, as the step says. |", "| seen | seen |")
        self.assertEqual(faults(card, self.INDEX), [])
        card = self.card().replace("| not yet seen | |", "| not yet seen | not yet seen |", 1)
        self.assertEqual(faults(card, self.INDEX), [])

    def test_a_line_with_no_mark_or_another_mark_is_named(self):
        for mark in ("", "done", "not seen", "Seen"):
            got = faults(self.card(mark=mark), self.INDEX)
            self.assertEqual(len(got), 26, mark)
            self.assertTrue(all("carries no mark" in fault for fault in got), mark)

    def test_what_a_person_writes_may_hold_the_stroke_between_the_columns(self):
        card = self.written_down().replace("| seen | Seen on the day, as the step says. |", "| seen | It printed a | b | seen |", 1)
        self.assertEqual(faults(card, self.INDEX), [])

    def test_a_line_with_no_place_for_what_was_seen_is_named(self):
        card = self.card().replace("| not yet seen | |", "| not yet seen |")
        got = faults(card, self.INDEX)
        self.assertEqual(len(got), 26)
        self.assertTrue(all("no place after the mark" in fault for fault in got))

    def test_a_card_filled_in_with_long_answers_each_on_one_line_has_no_fault(self):
        long = "The compare showed defaults.json =>, cope.md =>, known_marketplaces.json =>, settings.json => and <=; " * 12
        card = self.written_down().replace("Seen on the day, as the step says.", long.strip())
        self.assertGreater(len(card), 26 * 1000)
        self.assertEqual(faults(card, self.INDEX), [])
        # Filled in only in part: the first lines seen, the rest not yet.
        part = self.card(description="A made-up card.").replace("| not yet seen | |", "| seen | " + long.strip() + " |", 5)
        self.assertEqual(faults(part, self.INDEX), [])

    def test_an_answer_written_over_several_lines_is_named_as_that_fault_and_no_other(self):
        fault = ": what was seen is written over more than one line, and is to be on one line"
        block = "| seen | {\n  \"id\": \"made-up\",\n  \"enabled\": true\n} |"
        # In the first line, in a line in the middle, and in the last line of the table.
        for at in (0, 12, len(THINGS) - 1):
            lines = self.written_down().split("\n")
            rows = [n for n, line in enumerate(lines) if line.endswith("| seen | Seen on the day, as the step says. |")]
            self.assertEqual(len(rows), len(THINGS))
            lines[rows[at]] = lines[rows[at]].replace("| seen | Seen on the day, as the step says. |", block)
            self.assertEqual(faults("\n".join(lines), self.INDEX), [THINGS[at][0] + fault], at)
        # With an empty line inside the answer too.
        lines = self.written_down().split("\n")
        rows = [n for n, line in enumerate(lines) if line.endswith("| seen | Seen on the day, as the step says. |")]
        lines[rows[3]] = lines[rows[3]].replace("Seen on the day, as the step says. |", "The first line.\n\nThe second line. |")
        self.assertEqual(faults("\n".join(lines), self.INDEX), [THINGS[3][0] + fault])

    def test_a_line_marked_seen_with_nothing_written_of_what_was_seen_is_named(self):
        card = self.written_down().replace("| seen | Seen on the day, as the step says. |", "| seen | |", 1)
        self.assertEqual(faults(card, self.INDEX), [THINGS[0][0] + ": its line is marked 'seen' and nothing is written of what was seen"])

    def test_one_line_not_yet_seen_and_the_card_not_saying_so_is_a_fault(self):
        card = self.written_down().replace("| seen | Seen on the day, as the step says. |", "| not yet seen | |", 1)
        self.assertEqual(faults(card, self.INDEX), [f"a line reads '{NOT_YET}' and the card does not say '{NOT_SHOWN}'"])
        # Said only inside a line of a table, it is not said by the card.
        inside = card + "| " + NOT_SHOWN + " | |\n"
        self.assertEqual(len(faults(inside, self.INDEX)), 1)

    def test_a_description_that_says_nothing_has_been_seen_on_a_card_with_a_line_seen_is_a_fault(self):
        fault = f"the card's description says '{NOTHING_SEEN}' and a line is marked '{SEEN}' or holds what was seen"
        described = self.card(description="A made-up card. " + NOTHING_SEEN)
        one_seen = described.replace("| not yet seen | |", "| seen | Seen on the day. |", 1)
        self.assertEqual(faults(one_seen, self.INDEX), [fault])
        one_written = described.replace("| not yet seen | |", "| not yet seen | It was not what the card says. |", 1)
        self.assertEqual(faults(one_written, self.INDEX), [fault])

    def test_the_steps_out_of_order_are_a_fault(self):
        turned = THE_MAKER + THE_MACHINE + list(reversed(THE_STEPS)) + THE_TRIAL_ALONE + THE_REST + BY_HAND
        self.assertEqual(faults(self.card(things=turned), self.INDEX), ["the steps of the trial are not in the order of the spec"])

    def test_an_index_without_the_link_is_a_fault(self):
        self.assertEqual(faults(self.card(), "# Spec\n\n* [Another card](06-installing-cope-from-one-folder.md) - A line.\n"),
                         ["the index of the folder does not link to the card"])

    def test_a_card_of_another_type_is_a_fault(self):
        self.assertEqual(faults(self.card().replace("type: Note", "type: Spec"), self.INDEX), ["the card is not of type Note"])


def constant(source, name):
    """The text of a constant of the Gate's code, by its name."""
    found = re.search(r'pub const ' + name + r': &str = "([^"]*)";', source)
    assert found is not None, "the Gate's code holds the constant " + name
    return found.group(1)


def in_code_blocks(text):
    """The lines of a text that stand inside a code block."""
    inside, lines = False, []
    for line in text.replace("\r\n", "\n").split("\n"):
        if line.strip().startswith("```"):
            inside = not inside
        elif inside:
            lines.append(line.strip())
    return lines


class TheCardAgainstTheRealThing(unittest.TestCase):
    """The names the card states as fact, each read from where it is real."""

    @classmethod
    def setUpClass(cls):
        cls.card = read(CARD).replace("\r\n", "\n")
        cls.install = read(os.path.join(TOP, "gate", "src", "install.rs"))
        cls.setup = read(os.path.join(TOP, "gate", "src", "setup.rs"))
        cls.readme = read(os.path.join(TOP, "README.md")).replace("\r\n", "\n")
        cls.list = json.loads(read(os.path.join(TOP, "tools", "install", "install.json")))

    def line_of(self, thing):
        """The cells that say one thing, by the thing's name in the lists above."""
        phrases = dict(THINGS)[thing]
        lines = self.card.split("\n")
        at = lines_holding(lines, phrases)
        self.assertEqual(len(at), 1, thing)
        return at[0][1]

    def test_the_steps_name_the_reports_own_outcomes(self):
        installed = constant(self.install, "INSTALLED")
        missing = constant(self.install, "NOT_INSTALLED_MISSING")
        self.assertIn('the outcome is "' + installed + '"', self.line_of(THE_STEPS[4][0]))
        self.assertIn('outcome is "' + missing + '"', self.line_of(THE_STEPS[11][0]))
        self.assertIn('the outcome is "' + installed + '"', self.line_of(THE_STEPS[12][0]))
        self.assertIn('the outcome is "' + installed + '"', self.line_of(THE_REST[0][0]))

    def test_moved_from_is_what_a_report_says_of_a_folder_that_was_moved(self):
        # The sentence the report gives under 'moved' where the install mended the paths.
        said = re.search(r'"COPE\'s folder was (moved from) \{\} to \{\}, and the install mended the paths', self.install)
        self.assertIsNotNone(said, "the install's own sentence on a move")
        self.assertIn('"' + said.group(1) + '"', self.line_of(THE_REST[0][0]))
        self.assertEqual(constant(self.install, "MOVED_FROM"), "moved_from")

    def test_what_to_do_next_is_what_the_report_says_for_installed(self):
        said = re.search(r'format!\("Open another folder in a new session of \{\} and run \'/\{command\}\'\."', self.install)
        self.assertIsNotNone(said, "the install's own sentence on what to do next")
        self.assertIn("open another folder in a new session and run `/cope`", self.line_of(THE_STEPS[4][0]))
        command = os.path.splitext(os.path.basename(self.list["command_file"]["place"]))[0]
        self.assertEqual("/" + command, "/cope")

    def test_the_plugin_is_named_by_the_manifests_and_the_marketplace_files_own_names(self):
        market = json.loads(read(os.path.join(TOP, *self.list["plugin"]["marketplace_file"].split("/"))))
        source = market["plugins"][0]["source"].replace("./", "", 1)
        manifest = json.loads(read(os.path.join(TOP, source, ".claude-plugin", "plugin.json")))
        entry = '"id": "' + manifest["name"] + "@" + market["name"] + '"'
        for thing in (THE_STEPS[6][0], THE_TRIAL_ALONE[1][0], THE_REST[0][0]):
            self.assertIn(entry, self.line_of(thing), thing)
        # The plugin's folder inside the COPE folder is the marketplace file's own place for it.
        self.assertIn("after it `" + source + "`", self.line_of(THE_TRIAL_ALONE[1][0]))
        # The keys of Claude Code's list that the card names are keys the install reads from it.
        for key in ("readFromFolder", "enabled", "scope", "id"):
            self.assertIn('"' + key + '"', self.install, key)
            self.assertIn('`"' + key + '"', self.card, key)
        self.assertIn('const HOST_SCOPE: &str = "user";', self.install)
        self.assertIn('says `"user"`', self.line_of(THE_STEPS[6][0]))
        self.assertIn('cache\\' + market["name"], self.line_of(THE_STEPS[5][0]))

    def test_the_files_the_steps_look_for_are_at_the_places_the_list_and_the_gate_give(self):
        listing = self.line_of(THE_STEPS[3][0])
        for place in (self.list["defaults_file"], self.list["command_file"]["place"]):
            self.assertIn("`" + place.replace("/", "\\") + "`", listing, place)
        settings = constant(self.setup, "PROJECT_SETTINGS")
        set_up = self.line_of(THE_STEPS[8][0])
        self.assertIn("`" + settings.replace("/", "\\") + "`", set_up)
        template = json.loads(read(os.path.join(TOP, self.list["pieces"][1]["place"])))
        self.assertEqual(self.list["pieces"][1]["name"], "defaults_template")
        self.assertIn("a folder named `" + template["cards"] + "`", set_up)

    def test_the_commands_the_card_gives_are_the_readmes_own(self):
        code = in_code_blocks(self.readme)
        for command in ("claude", "/cope"):
            self.assertIn(command, code, "the README has no code block with the line: " + command)
            self.assertIn("`" + command + "`", self.card, "the card does not give the command: " + command)
        # The three that build the Gate by hand are the card's own since COPE is cloned and built: the README gives
        # the build step in their place. The card is the trial of the zip, and keeps them.
        for command in ("cd gate", "cargo build --release", "target\\release\\cope-gate.exe version"):
            self.assertIn("`" + command + "`", self.card, "the card does not give the command: " + command)
        # The command that starts Claude Code stands whole in a code block of the card too.
        self.assertIn("claude", in_code_blocks(self.card))
        # The commands that show a program is there are the README's, which are the list's: the card gives none of its own.
        for need in self.list["needs"]:
            typed = " ".join(need["command"][:2])
            self.assertTrue(any(line.startswith(typed) for line in code), typed)
        # The parts of the README the card sends its reader to are there under those names.
        for heading in ("Open a terminal in a folder", "Installing"):
            self.assertIn('under "' + heading + '"', self.card)
            self.assertTrue(re.search(r"(?m)^#+ " + re.escape(heading) + "$", self.readme), heading)
        for words in ("open the folder in File Explorer, click the address bar, type `powershell` and press Enter",):
            self.assertIn(words, self.card)
        for words in ("Open File Explorer", "Click the address bar", "Type `powershell` and press Enter", "`is not recognized`"):
            self.assertIn(words, self.readme)

    def test_the_card_says_where_it_goes_when_it_is_filled_in(self):
        for words in ("send this file back to whoever gave you the zip", "They put it on COPE's map", "change the description", "write the map's indexes again"):
            self.assertIn(words, self.card)
        # The description is changed as soon as one line holds an answer, and not only when every line reads seen.
        rules = self.card.split("# How to fill it in")[1].split("\n# ")[0]
        last = [line for line in rules.split("\n") if line.startswith("8. ")]
        self.assertEqual(len(last), 1)
        self.assertIn("As soon as one line holds an answer, they change the description at the very top", last[0])
        self.assertIn("and write the map's indexes again", last[0])
        self.assertNotIn("They also change the description", self.card)
        # Only the sentence in bold waits for every line to read seen.
        every = last[0].index("If every line reads `seen`")
        self.assertGreater(every, last[0].index("As soon as one line holds an answer"))
        self.assertIn("take away the sentence in bold", last[0][every:])
        self.assertNotIn("change the description", last[0][every:])
        self.assertIn("map\\gate\\specs\\" + CARD_NAME, self.card)

    def test_the_card_says_how_to_list_the_two_folders_into_a_file_and_compare_two_lists(self):
        code = in_code_blocks(self.card)
        listing = [line for line in code if line.startswith("Get-ChildItem")]
        self.assertEqual(len(listing), 1)
        for words in ('"$HOME\\.claude"', '"$HOME\\.cope"', "-Recurse", "LastWriteTime", 'Set-Content "$HOME\\cope-trial-list-1.txt"'):
            self.assertIn(words, listing[0])
        self.assertIn('Compare-Object (Get-Content "$HOME\\cope-trial-list-1.txt") (Get-Content "$HOME\\cope-trial-list-2.txt")', code)

    def test_nothing_on_the_card_says_a_trial_showed_a_thing(self):
        low = self.card.lower()
        for claim in ("trial showed", "trial has shown", "was shown", "has been shown"):
            self.assertNotIn(claim, low)
        # That the Gate runs in every session was not seen: it is said as expected.
        self.assertNotIn("the Gate runs in every session", self.card)
        self.assertIn("the Gate is expected to run in every session", self.line_of(THE_REST[0][0]))

    def test_how_to_fill_it_in_says_each_answer_goes_on_one_line(self):
        rules = self.card.split("# How to fill it in")[1].split("\n# ")[0]
        for words in ("Write each answer on one line", "Do not press Enter inside an answer"):
            self.assertIn(words, rules)
        # No line asks for a block or for several lines.
        for asked in ("Write the whole block", "Write every line", "what the compare printed"):
            self.assertNotIn(asked, self.card)

    def test_no_line_asks_for_a_path_that_holds_the_persons_account_name(self):
        for asked in ("where its file was", "Write every line of the compare", "Write the whole block"):
            self.assertNotIn(asked, self.card)
        # Each line that asks for what a list, a compare or Claude Code's list of plugins showed asks for names, with
        # no whole path, or with the home folder written as 'the home folder'.
        for thing in (THE_STEPS[5][0], THE_STEPS[11][0]):
            self.assertIn("Write no whole path", self.line_of(thing), thing)
        self.assertIn('written as "the home folder"', self.line_of(THE_TRIAL_ALONE[1][0]))
        # Where a step asks what Claude told of each program and where, or what Claude Code asked, which shows the
        # folder's whole path, the line says how the home folder is written. A COPE folder that is not under the home
        # folder is written as 'the COPE folder'.
        for thing in (THE_STEPS[2][0], THE_STEPS[4][0]):
            self.assertIn('write your home folder as "the home folder"', self.line_of(thing), thing)
            self.assertIn("no whole path", self.line_of(thing), thing)
        self.assertIn("each of the programs found and where", self.line_of(THE_STEPS[4][0]))
        self.assertIn("to trust the folder", self.line_of(THE_STEPS[2][0]))
        plugin = self.line_of(THE_TRIAL_ALONE[1][0])
        self.assertIn("not under your home folder", plugin)
        self.assertIn('written as "the COPE folder"', plugin)
        # The listing files hold whole paths: the card says they stay on the machine.
        self.assertIn("Do not send the list files", self.card)

    def test_the_sentence_over_the_lines_of_the_machine_is_true_of_them(self):
        part = self.card.split("\n# The machine\n")[1].split("\n# ")[0]
        rows = rows_of(part.split("\n"))
        self.assertEqual(len(rows), len(THE_MACHINE))
        ordinal = ["first", "second", "third", "fourth"]
        to_see = [ordinal[n] for n, row in enumerate(rows) if "You should see" in row[1]]
        nothing = [ordinal[n] for n, row in enumerate(rows) if "You should see" not in row[1]]
        self.assertEqual((to_see, nothing), (["third"], ["first", "second", "fourth"]))
        said = "For the " + ", the ".join(nothing[:-1]) + " and the " + nothing[-1] + " line there is nothing you should see"
        self.assertIn(said, part)
        self.assertIn("The " + to_see[0] + " line says what you should see", part)
        # The line that says what to see is the one on Rust, and it says when to leave the mark.
        self.assertIn("cargo --version", rows[2][1])
        self.assertIn("leave the mark as it is", rows[2][1])
        # The line kept open through the whole trial says when its mark changes.
        self.assertIn("Keep this line open through the whole trial", rows[3][1])
        self.assertIn("Change its mark to `seen` at the end of the trial", rows[3][1])
        # Claude Code may not be there yet: the line says what to write then.
        self.assertIn('write "not there yet"', rows[1][1])
        # The zip is unpacked before these lines are done.
        self.assertIn("You have already unpacked the zip", part)

    def test_the_steps_are_done_in_the_order_they_stand(self):
        first, second = self.line_of(THE_STEPS[3][0]), self.line_of(THE_STEPS[5][0])
        self.assertNotIn("after the yes", first)
        self.assertNotIn("the second list", first)
        self.assertNotIn("before the yes", second)
        rows = rows_of(self.card.split("\n# The steps\n")[1].split("\n# ")[0].split("\n"))
        self.assertEqual([row[1].split(" | ")[0] for row in rows], [str(n) for n in range(1, len(THE_STEPS) + 1)])

    def test_the_line_on_the_tool_servers_is_done_in_a_new_session_and_not_in_one_that_was_closed(self):
        # Step 12 has every Claude Code session closed, and the line on '/mcp' is done after it.
        self.assertIn("Close every Claude Code session.", self.line_of(THE_STEPS[11][0]))
        self.assertNotIn("the session of step 8", self.card)
        self.assertNotIn("In the session of", self.card)
        line = self.line_of(THE_TRIAL_ALONE[2][0])
        self.assertTrue(line.startswith("Open the folder of step 8 in Claude Code again, which starts a new session"), line[:120])
        self.assertIn("started after the install", line)
        self.assertIn("type `/mcp` and press Enter", line)
        # The line stands after the steps, as before: the mending is in its words and not in its place.
        lines = self.card.split("\n")
        at = lambda thing: lines_holding(lines, dict(THINGS)[thing])[0][0]
        self.assertGreater(at(THE_TRIAL_ALONE[2][0]), at(THE_STEPS[11][0]))

    def test_step_8_says_to_note_what_a_later_line_asks_for(self):
        step = self.line_of(THE_STEPS[7][0])
        self.assertTrue(step.startswith("8 | "), step[:20])
        self.assertIn("Note whether Claude Code asks your leave to read a file, and what you answered", step)
        # The later line that asks for it.
        later = self.line_of(THE_TRIAL_ALONE[0][0])
        self.assertIn("Think back to step 8", later)
        self.assertIn("what you answered", later)

    def test_no_line_says_a_line_of_a_listing_ends_in_a_files_name(self):
        # Every line of the listing ends in a size and a time, and in the compare in a mark: none ends in a name.
        self.assertNotIn("ends in", self.card)
        for thing in (THE_STEPS[3][0], THE_STEPS[5][0]):
            line = self.line_of(thing)
            for name in ("`.cope\\defaults.json`", "`.claude\\commands\\cope.md`"):
                self.assertIn(name, line, thing)
        self.assertIn("no line that holds `.cope\\defaults.json`", self.line_of(THE_STEPS[3][0]))
        self.assertIn("none that holds `.claude\\commands\\cope.md`", self.line_of(THE_STEPS[3][0]))
        second = self.line_of(THE_STEPS[5][0])
        self.assertIn("a line that holds `.cope\\defaults.json`", second)
        self.assertIn("a line that holds `.claude\\commands\\cope.md`", second)
        # Where the window cuts a long line short, step 6 says what to do.
        for words in ("cuts a long line short with three dots", "make the window wider",
                      "look for the name with Ctrl+F in the saved file", "`cope-trial-list-2.txt`"):
            self.assertIn(words, second)


class TheJourneysCard(unittest.TestCase):
    """The journey the trial's card belongs to no longer says that nothing of it is built."""

    @classmethod
    def setUpClass(cls):
        cls.journey = read(JOURNEY).replace("\r\n", "\n")
        cls.findings = [line for line in cls.journey.split("\n# Findings\n")[1].split("\n") if re.match(r"\d+\. ", line)]

    def test_its_third_finding_says_the_journey_is_built_and_not_yet_shown_and_links_the_spec_and_the_trials_card(self):
        self.assertNotIn("Nothing of this journey is built", self.journey)
        self.assertEqual(len(self.findings), 3)
        third = self.findings[2]
        self.assertTrue(third.startswith("3. **The journey is built and not yet shown.**"), third)
        self.assertIn("](/gate/specs/06-installing-cope-from-one-folder.md)", third)
        self.assertIn("](/gate/specs/" + CARD_NAME + ")", third)
        low = third.lower()
        for claim in ("trial showed", "trial has shown", "was shown", "has been shown"):
            self.assertNotIn(claim, low)

    def test_its_first_finding_still_says_steps_1_to_6_open_into_no_story(self):
        self.assertTrue(self.findings[0].startswith("1. **Steps 1 to 6 have no story to open into.**"), self.findings[0])
        self.assertTrue(self.findings[1].startswith("2. **Windows only, and COPE runs from where it was unpacked.**"), self.findings[1])


if __name__ == "__main__":
    unittest.main()
