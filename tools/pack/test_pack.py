# Tests of the pack step: the search, 'python tools/pack/pack.py --search-only', and below it the making of the
# folder and the zip, 'python tools/pack/pack.py --out <folder>'.
#
# Every test makes its own made-up git repository in a temporary folder, with a made-up list of forms, and runs
# pack.py as a program: its command line, what it prints and the code it ends with are the only things looked at.
# The name, the account, the folders and the email below are all made up. None of the real forms is in this file.
#
#   python -B tools/pack/test_pack.py
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
import zipfile

PACK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pack.py")

FIRST = "Zorblat"
SURNAME = "Snarkle"
ACCOUNT = "QuixV"
FOLDERS = ["Plonk", "TheWidgetry", "FROB_NIX"]
OTHER_FOLDER = "Glimmerhold"
EMAIL = "zed@wibble.example"

LIST = (
    "# A made-up list, for the test of the search.\n"
    "\n"
    "first-name: Zorblat\n"
    "licensor-surname: Snarkle\n"
    "account: QuixV\n"
    "folder: Plonk\n"
    "folder: TheWidgetry\n"
    "folder: FROB_NIX\n"
    "other-folder: Glimmerhold\n"
    "email: zed@wibble.example\n"
)

# The made-up repository, clean: no file but the list holds a form. '{}' is where a test plants something.
CARD = (
    "---\n"
    "type: Spec\n"
    "verified: {{ by: human:{mark}, at: 2026-01-01T00:00:00Z }}\n"
    "---\n"
    "\n"
    "The words of the card. {words}\n"
)
SOURCE = (
    "fn main() {{\n"
    "    // A comment in source. {comment}\n"
    "    println!(\"started\");\n"
    "}}\n"
)
TEST_DATA = (
    "#[test]\n"
    "fn reads_the_settings() {{\n"
    "    let at = \"{data}\";\n"
    "    assert!(!at.is_empty());\n"
    "}}\n"
)

# Each place a form is planted in: the file, the text it is made from, the word of that text, and the line it is on.
PLACES = {
    "a card's mark": ("map/card.md", CARD, "mark", 3),
    "a card's own words": ("map/card.md", CARD, "words", 6),
    "a comment in source": ("gate/src/main.rs", SOURCE, "comment", 2),
    "a test's data": ("gate/tests/settings.rs", TEST_DATA, "data", 3),
}
CLEAN = {"mark": "author", "words": "Nothing here.", "comment": "Nothing here.", "data": "somewhere"}

# Every form that is searched for, as the list gives it.
SEARCHED = [FIRST, ACCOUNT] + FOLDERS + [OTHER_FOLDER, EMAIL]


def remove_for_real(folder):
    """Removes a test's temp folder, and fails where it cannot. Git marks its own files read-only, and on Windows
    such a file is not removed until the mark is cleared: so the mark is cleared and the removal tried again."""
    def again(function, path, _):
        os.chmod(path, stat.S_IWRITE)
        function(path)
    if sys.version_info >= (3, 12):
        shutil.rmtree(folder, onexc=again)
    else:
        shutil.rmtree(folder, onerror=again)


class Repository(unittest.TestCase):
    def setUp(self):
        self.top = tempfile.mkdtemp(prefix="pack-test-")
        self.addCleanup(remove_for_real, self.top)
        self.repo = os.path.join(self.top, "made up repository")
        os.mkdir(self.repo)
        self.list = os.path.join(self.repo, "tools", "pack", "forms.txt")
        self.write("tools/pack/forms.txt", LIST)
        self.write(".gitignore", "*.tmp\ngate/target/\n")
        self.write("README.md", "# A made-up COPE\n")
        self.write("playbooks/runner/CREDITS.md", "Credits.\n")
        self.write("tools/okf/check.py", "# a tool\n")
        self.write("gate/Cargo.toml", "[package]\nname = \"gate\"\n")
        for name in PLACES:
            self.clean(name)
        self.git("init", "-q")
        self.git("add", "-A")

    def git(self, *args):
        done = subprocess.run(["git", "-C", self.repo, *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        self.assertEqual(done.returncode, 0, done.stdout.decode("utf-8", "replace"))

    def write(self, path, text):
        whole = os.path.join(self.repo, *path.split("/"))
        os.makedirs(os.path.dirname(whole), exist_ok=True)
        with open(whole, "w", encoding="utf-8", newline="") as f:
            f.write(text)

    def clean(self, place):
        path, text, _, _ = PLACES[place]
        self.write(path, text.format(**CLEAN))

    def plant(self, place, what):
        """Puts 'what' in one place of the made-up repository; gives the line pack.py is to name, less the forms."""
        path, text, word, line = PLACES[place]
        self.write(path, text.format(**dict(CLEAN, **{word: what})))
        return f"{path}:{line}"

    def search(self, *more):
        """Runs the search on the made-up repository; gives the ending code and what it printed, line by line."""
        done = subprocess.run(
            [sys.executable, "-B", PACK, "--search-only", "--repository", self.repo, "--list", self.list, *more],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        return done.returncode, done.stdout.decode("utf-8").splitlines()

    def finds(self, where_and_forms, *more):
        """Asserts the search ends with a code that is not 0 and prints exactly these lines: {'file:line': [forms]}."""
        code, printed = self.search(*more)
        self.assertNotEqual(code, 0)
        found = {}
        for line in printed:
            where, _, forms = line.rpartition(": ")
            found[where] = sorted(forms.split(", "))
        self.assertEqual(found, {where: sorted(forms) for where, forms in where_and_forms.items()})
        self.assertEqual(len(printed), len(where_and_forms))

    def finds_nothing(self, *more):
        code, printed = self.search(*more)
        self.assertEqual(printed, [])
        self.assertEqual(code, 0)


class TheFormsInText(Repository):
    def test_with_nothing_planted_the_code_is_0(self):
        self.finds_nothing()

    def test_each_form_in_each_place_is_found_with_its_file_and_line(self):
        for form in SEARCHED:
            for place in PLACES:
                with self.subTest(form=form, place=place):
                    where = self.plant(place, form)
                    self.finds({where: [form]})
                    self.clean(place)

    def test_the_first_name_after_human_in_a_mark_is_found(self):
        self.plant("a card's mark", "zorblat")
        self.finds({"map/card.md:3": [FIRST]})

    def test_the_account_and_the_folders_as_a_path_in_each_kind_of_slash(self):
        path = ["C:", "Users", "QuixV", "Documents", "Plonk", "TheWidgetry", "projects", "FROB_NIX", "gate"]
        for slash in ["/", "\\", "\\\\"]:
            for place in ["a card's own words", "a comment in source", "a test's data"]:
                with self.subTest(slash=slash, place=place):
                    where = self.plant(place, slash.join(path))
                    self.finds({where: [ACCOUNT] + FOLDERS})
                    self.clean(place)

    def test_letter_case_is_not_counted(self):
        for form, written in [(FIRST, "ZORBLAT"), (FIRST, "zorblat"), (ACCOUNT, "quixv"), (ACCOUNT, "QUIXV"),
                              (FOLDERS[1], "thewidgetry"), (FOLDERS[2], "frob_nix"), (OTHER_FOLDER, "GLIMMERHOLD"),
                              (EMAIL, "Zed@Wibble.Example")]:
            with self.subTest(written=written):
                where = self.plant("a card's own words", f"It was {written} then.")
                self.finds({where: [form]})

    def test_the_account_inside_a_longer_word_is_found(self):
        where = self.plant("a comment in source", "see xquixvy_home")
        self.finds({where: [ACCOUNT]})

    def test_the_first_name_inside_a_longer_word_is_not_found(self):
        self.plant("a card's own words", "A zorblatish thing, a prezorblat, Zorblats and zorblat2.")
        self.finds_nothing()

    def test_a_folder_inside_a_longer_word_is_not_found(self):
        self.plant("a card's own words", "Plonked, replonk, TheWidgetryShop, xFROB_NIX and FROB_NIX2.")
        self.finds_nothing()

    def test_the_first_name_followed_by_the_licensors_surname_passes(self):
        self.plant("a card's own words", "Copyright (c) 2026 Zorblat Snarkle")
        self.finds_nothing()

    def test_the_first_name_followed_by_another_word_does_not_pass(self):
        where = self.plant("a card's own words", "Copyright (c) 2026 Zorblat Other, and Snarkle later")
        self.finds({where: [FIRST]})

    def test_a_line_that_holds_the_name_twice_passes_only_where_the_surname_follows(self):
        where = self.plant("a card's own words", "Zorblat Snarkle wrote it and Zorblat read it.")
        self.finds({where: [FIRST]})

    def test_two_lines_that_hold_forms_are_each_named(self):
        self.plant("a card's own words", "Kept in Glimmerhold.")
        self.plant("a test's data", "zed@wibble.example")
        self.finds({"map/card.md:6": [OTHER_FOLDER], "gate/tests/settings.rs:3": [EMAIL]})


class TheFilesThatAreSearched(Repository):
    def test_the_list_itself_among_the_files_that_ship_is_not_reported(self):
        self.git("ls-files", "--error-unmatch", "tools/pack/forms.txt")  # git holds it, under 'tools', with every form
        self.finds_nothing()
        self.finds_nothing("--with-new-files")

    def test_a_list_kept_elsewhere_in_the_repository_is_not_read_either(self):
        self.write("tools/other-list.txt", LIST)
        self.git("add", "-A")
        self.list = os.path.join(self.repo, "tools", "other-list.txt")
        self.finds_nothing()

    def test_the_plugins_server_file_is_never_read(self):
        self.write("plugin/.mcp.json", '{ "command": "C:/Users/QuixV/Documents/Plonk/gate.exe" }\n')
        self.write("plugin/commands/cope.md", "Seat the Orc.\n")
        self.git("add", "-A")
        self.finds_nothing()
        self.finds_nothing("--with-new-files")

    def test_each_place_that_ships_is_searched(self):
        for path in ["README.md", "CLAUDE.md", ".claude-plugin/marketplace.json", "plugin/commands/cope.md",
                     "playbooks/runner/build/builder.md", "workbooks/rust/entries/one.md", "tools/okf/index.mjs",
                     "defaults.template.json", "map/gate/specs/01.md", "gate/Cargo.toml", "gate/Cargo.lock",
                     "gate/build.rs", "gate/src/bin/helper.rs", "gate/web/page.html", "gate/tests/common/mod.rs",
                     "gate/README.md"]:
            with self.subTest(path=path):
                self.write(path, "one line\nby Zorblat\n")
                self.git("add", "-A")
                self.finds({f"{path}:2": [FIRST]})
                self.write(path, "one line\n")

    def test_a_file_git_holds_outside_the_places_that_ship_is_not_searched(self):
        for path in ["research/notes.md", "wayfinder/route.md", "gate/notes.md", "gate/benches/b.rs", "NOTES.md",
                     ".gitignore"]:
            self.write(path, "by Zorblat\n")
        self.git("add", "-A")
        self.finds_nothing()
        self.finds_nothing("--with-new-files")

    def test_a_file_is_read_as_it_stands_in_the_working_copy_not_as_git_holds_it(self):
        self.write("map/other.md", "by Zorblat\n")
        self.git("add", "-A")
        self.write("map/other.md", "by the author\n")
        self.finds_nothing()

    def test_a_file_git_does_not_hold_is_read_only_with_new_files(self):
        self.write("map/new-card.md", "one\ntwo\nby Zorblat\n")
        self.write("gate/src/new.rs", "// kept in Glimmerhold\n")
        self.finds_nothing()
        self.finds({"map/new-card.md:3": [FIRST], "gate/src/new.rs:1": [OTHER_FOLDER]}, "--with-new-files")

    def test_a_new_file_outside_the_places_that_ship_is_not_read(self):
        self.write("research/new.md", "by Zorblat\n")
        self.write("gate/new.md", "by Zorblat\n")
        self.finds_nothing("--with-new-files")

    def test_a_file_git_ignores_is_read_in_neither_case(self):
        self.write("map/scratch.tmp", "by Zorblat\n")
        self.write("gate/target/debug/notes.md", "by Zorblat\n")
        self.finds_nothing()
        self.finds_nothing("--with-new-files")

    def test_a_file_git_holds_that_was_deleted_from_the_working_copy_is_passed_over(self):
        self.plant("a card's own words", "by Zorblat")
        self.write("tools/okf/check.py", "# by Zorblat\n")
        self.git("add", "-A")
        os.remove(os.path.join(self.repo, "map", "card.md"))
        self.finds({"tools/okf/check.py:1": [FIRST]})
        os.remove(os.path.join(self.repo, "tools", "okf", "check.py"))
        self.finds_nothing()
        self.finds_nothing("--with-new-files")

    def test_only_keeps_the_search_to_the_places_named(self):
        card = self.plant("a card's own words", "by Zorblat")
        source = self.plant("a comment in source", "by Zorblat")
        data = self.plant("a test's data", "Glimmerhold")
        self.finds({card: [FIRST], source: [FIRST], data: [OTHER_FOLDER]})
        self.finds({card: [FIRST]}, "--only", "map")
        self.finds({card: [FIRST]}, "--only", "map/card.md")
        self.finds({source: [FIRST]}, "--only", "gate/src")
        self.finds({source: [FIRST], data: [OTHER_FOLDER]}, "--only", "gate/src", "gate/tests/settings.rs")
        self.finds({card: [FIRST], data: [OTHER_FOLDER]}, "--only", "tools", "map/", "gate\\tests")
        self.finds_nothing("--only", "tools", "playbooks")
        self.finds_nothing("--only", "map/car")  # a place is a file or a folder, not the start of a name

    def test_only_does_not_add_a_place_that_does_not_ship(self):
        self.write("research/notes.md", "by Zorblat\n")
        self.write("gate/notes.md", "by Zorblat\n")
        self.git("add", "-A")
        self.finds_nothing("--only", "research", "gate")
        self.finds_nothing("--only", "research", "gate", "--with-new-files")

    def test_only_with_new_files_reads_a_new_file_inside_the_places_named(self):
        self.write("tools/pack/new.py", "# by Zorblat\n")
        self.write("map/new-card.md", "by Zorblat\n")
        self.finds_nothing("--only", "tools")
        self.finds({"tools/pack/new.py:1": [FIRST]}, "--only", "tools", "--with-new-files")

    def test_without_search_only_nothing_is_searched_and_the_code_is_not_0(self):
        self.plant("a card's own words", "by Zorblat")
        done = subprocess.run([sys.executable, "-B", PACK, "--repository", self.repo, "--list", self.list],
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertNotEqual(done.returncode, 0)
        self.assertEqual(done.stdout, b"")

    def test_a_list_that_is_not_there_is_not_taken_as_nothing_found(self):
        code, printed = self.search("--list", os.path.join(self.top, "no-such-list.txt"))
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])


class FilesThatAreNotPlainText(Repository):
    def write_bytes(self, path, data):
        whole = os.path.join(self.repo, *path.split("/"))
        os.makedirs(os.path.dirname(whole), exist_ok=True)
        with open(whole, "wb") as f:
            f.write(data)

    def prints(self, lines, *more):
        code, printed = self.search(*more)
        self.assertEqual(sorted(printed), sorted(lines))
        self.assertNotEqual(code, 0)

    def test_a_text_file_in_two_byte_letters_with_no_mark_at_its_start_is_searched(self):
        for form, written in [(FIRST, "agreed by zorblat."), (ACCOUNT, "at C:/Users/QuixV/x"), (FOLDERS[0], "in Plonk\n")]:
            with self.subTest(form=form):
                self.write_bytes("map/wide.md", ("# A card\n\n" + written + "\n").encode("utf-16-le"))
                self.git("add", "-A")
                self.prints([f"map/wide.md: {form}: 1 times"])

    def test_a_file_that_is_not_text_is_searched_as_bytes_with_the_form_and_the_count(self):
        not_utf8 = b"\x80\x81\xfe\xff\x00\x90"
        data = not_utf8 + b"by Zorblat." + not_utf8 + "by Zorblat. by zorblat.".encode("utf-16-le") + not_utf8
        self.write_bytes("gate/web/picture.bin", data)
        self.git("add", "-A")
        self.prints(["gate/web/picture.bin: Zorblat: 3 times"])

    def test_a_file_that_is_not_text_and_holds_no_form_passes(self):
        self.write_bytes("gate/web/picture.bin", b"\x80\x81\xfe\xff\x00\x90 nothing \x00\x00")
        self.write_bytes("map/wide.md", "# A card\n".encode("utf-16-le"))
        self.git("add", "-A")
        self.finds_nothing()


class TheNamesOfFilesAndFolders(Repository):
    def test_a_file_named_with_the_first_name_is_reported_as_a_find_in_its_name(self):
        self.write("map/zorblat-notes.md", "Nothing here.\n")
        self.git("add", "-A")
        code, printed = self.search()
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, ["map/zorblat-notes.md: in its name: Zorblat"])

    def test_a_file_inside_a_folder_named_with_a_folder_form_is_reported(self):
        self.write("tools/Plonk/deep/tool.py", "# nothing here\n")
        self.git("add", "-A")
        code, printed = self.search()
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, ["tools/Plonk/deep/tool.py: in its name: Plonk"])

    def test_a_name_and_the_contents_are_each_reported(self):
        self.write("map/quixv.md", "one\nkept in Glimmerhold\n")
        self.git("add", "-A")
        code, printed = self.search()
        self.assertNotEqual(code, 0)
        self.assertEqual(sorted(printed), ["map/quixv.md: in its name: QuixV", "map/quixv.md:2: Glimmerhold"])

    def test_a_name_follows_the_rules_of_a_line_of_text(self):
        self.write("map/zorblatish.md", "a longer word\n")
        self.write("map/Zorblat Snarkle.md", "the licensor\n")
        self.git("add", "-A")
        self.finds_nothing()

    def test_a_name_is_kept_to_the_places_named_by_only(self):
        self.write("map/zorblat-notes.md", "Nothing here.\n")
        self.git("add", "-A")
        self.finds_nothing("--only", "tools", "gate")
        self.finds({"map/zorblat-notes.md: in its name": [FIRST]}, "--only", "map")

    def test_the_name_of_a_new_file_is_searched_only_with_new_files(self):
        self.write("tools/Plonk/tool.py", "# nothing here\n")
        self.finds_nothing()
        self.finds({"tools/Plonk/tool.py: in its name": [FOLDERS[0]]}, "--with-new-files")
        self.finds_nothing("--with-new-files", "--only", "map")

    def test_the_name_of_a_file_outside_the_places_that_ship_or_that_git_ignores_is_not_searched(self):
        self.write("research/zorblat.md", "Nothing here.\n")
        self.write("map/zorblat.tmp", "Nothing here.\n")
        self.git("add", "-A")
        self.finds_nothing("--with-new-files")


class ThePassForTheLicensor(Repository):
    BETWEEN = {"a dot": ".", "an underscore": "_", "two spaces": "  ", "a line end": "\n", "a tab": "\t",
               "a comma and a space": ", ", "an at sign": "@"}

    def gate(self, data):
        path = os.path.join(self.top, "stand-in-gate.exe")
        with open(path, "wb") as f:
            f.write(data)
        return path

    def test_in_text_the_first_name_passes_only_with_one_space_before_the_surname(self):
        self.plant("a card's own words", "(c) Zorblat Snarkle")
        self.finds_nothing()
        for name, between in self.BETWEEN.items():
            with self.subTest(between=name):
                where = self.plant("a card's own words", f"(c) Zorblat{between}Snarkle")
                self.finds({where: [FIRST]})

    def test_in_the_gate_the_first_name_passes_only_with_one_space_before_the_surname(self):
        between = dict(self.BETWEEN, **{"a NUL": "\x00"})
        for encoding in ["ascii", "utf-16-le"]:
            one_space = b"\xff\xff" + "(c) Zorblat Snarkle".encode(encoding) + b"\xff\xff"
            code, printed = self.search("--gate", self.gate(one_space))
            self.assertEqual((code, printed), (0, []), encoding)
            for name, sign in between.items():
                with self.subTest(between=name, encoding=encoding):
                    path = self.gate(b"\xff\xff" + f"(c) Zorblat{sign}Snarkle".encode(encoding) + b"\xff\xff")
                    code, printed = self.search("--gate", path)
                    self.assertNotEqual(code, 0)
                    self.assertEqual(printed, [f"{path}: {FIRST}: 1 times"])

    def test_a_one_byte_name_with_a_nul_and_a_two_byte_surname_does_not_pass(self):
        path = self.gate(b"\xff\xffZorblat \x00" + "Snarkle".encode("utf-16-le") + b"\xff\xff")
        code, printed = self.search("--gate", path)
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [f"{path}: {FIRST}: 1 times"])


class TheBuiltGate(Repository):
    def gate(self, data):
        path = os.path.join(self.top, "stand-in-gate.exe")
        with open(path, "wb") as f:
            f.write(data)
        return path

    def gate_finds(self, data, forms_and_times):
        """Asserts the code is not 0 and what is printed is, for each form, the Gate's file, the form and the count."""
        path = self.gate(data)
        code, printed = self.search("--gate", path)
        self.assertNotEqual(code, 0)
        self.assertEqual(sorted(printed), sorted(f"{path}: {form}: {n} times" for form, n in forms_and_times.items()))

    def gate_finds_nothing(self, data):
        code, printed = self.search("--gate", self.gate(data))
        self.assertEqual(printed, [])
        self.assertEqual(code, 0)

    BYTES = b"\x7fELF\x00\x01\xff\xfe\x00\x90"

    def test_a_gate_that_holds_no_form_passes(self):
        self.gate_finds_nothing(self.BYTES + b"panicked at src/main.rs" + "started".encode("utf-16-le") + self.BYTES)

    def test_each_form_in_one_byte_letters_is_found_with_its_count(self):
        for form in SEARCHED:
            with self.subTest(form=form):
                one = b"\x00at " + form.encode("ascii") + b"\x00\xff"
                self.gate_finds(self.BYTES + one + self.BYTES + one + self.BYTES, {form: 2})

    def test_each_form_in_two_byte_letters_is_found_with_its_count(self):
        for form in SEARCHED:
            with self.subTest(form=form):
                two = "at ".encode("utf-16-le") + form.encode("utf-16-le") + b"\x00\x00\xff"
                self.gate_finds(self.BYTES + two * 3 + self.BYTES, {form: 3})

    def test_one_byte_and_two_byte_letters_are_counted_together(self):
        data = b"at Zorblat." + self.BYTES + "by Zorblat.".encode("utf-16-le") + self.BYTES + b"(zorblat)"
        self.gate_finds(data, {FIRST: 3})

    def test_the_account_and_the_folders_as_a_path_in_each_kind_of_slash(self):
        path = ["C:", "Users", "QuixV", "Documents", "Plonk", "TheWidgetry", "projects", "FROB_NIX", "gate"]
        for slash in ["/", "\\", "\\\\"]:
            for encoding in ["ascii", "utf-16-le"]:
                with self.subTest(slash=slash, encoding=encoding):
                    data = self.BYTES + slash.join(path).encode(encoding) + self.BYTES
                    self.gate_finds(data, {ACCOUNT: 1, FOLDERS[0]: 1, FOLDERS[1]: 1, FOLDERS[2]: 1})

    def test_letter_case_is_not_counted(self):
        self.gate_finds(b"\x00QUIXV\x00\xff\xff" + "zorblat".encode("utf-16-le") + b"\xff\xff", {ACCOUNT: 1, FIRST: 1})

    def test_the_account_inside_a_longer_word_is_found_and_the_first_name_is_not(self):
        data = b"xquixvy prezorblat zorblatish " + "xquixvy prezorblat zorblatish".encode("utf-16-le")
        self.gate_finds(data, {ACCOUNT: 2})

    def test_the_first_name_followed_by_the_licensors_surname_passes(self):
        self.gate_finds_nothing(b"(c) Zorblat Snarkle\x00" + "(c) Zorblat Snarkle".encode("utf-16-le"))

    def test_the_gate_is_searched_as_well_as_the_files(self):
        where = self.plant("a card's own words", "by Zorblat")
        path = self.gate(b"\x00Glimmerhold\x00")
        code, printed = self.search("--gate", path)
        self.assertNotEqual(code, 0)
        self.assertEqual(sorted(printed), sorted([f"{where}: {FIRST}", f"{path}: {OTHER_FOLDER}: 1 times"]))

    def test_a_gate_that_is_not_named_is_not_read(self):
        self.gate(b"\x00Zorblat\x00")
        self.finds_nothing()

    def test_a_gate_that_is_named_and_is_not_there_is_not_taken_as_nothing_found(self):
        code, printed = self.search("--gate", os.path.join(self.top, "no-such-gate.exe"))
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])


# ---- The pack step itself: 'python tools/pack/pack.py --out <folder>' ----
#
# A made-up repository with the layout of the real one. The Gate is a stand-in: a file of bytes named with '--gate',
# or what a stand-in for cargo writes. No test builds a Gate, needs Rust, or runs the pack step on a real repository.

TOP = "COPE"  # the one top folder, and the zip's name less '.zip'
GATE_PLACE = "programs/the gate/made-up-gate.exe"  # where the made-up install.json puts the Gate
GATE = b"MZ\x90\x00\x03\xff\xfe a stand-in for the built Gate \x00\x80\x81" + "started".encode("utf-16-le")
INSTALL_JSON = (
    '{\n  "pieces": [\n'
    '    { "name": "defaults_template", "place": "defaults.template.json", "is": "file" },\n'
    '    { "name": "gate", "place": "programs/the gate/made-up-gate.exe", "is": "file" }\n'
    "  ]\n}\n"
).encode("ascii")

# Every file that is to ship, with its bytes. Among them: line ends of both kinds, a mark at a file's start, bytes
# that are not text, and names that hold a space.
SHIPS = {
    "README.md": b"# A made-up COPE\r\nThis line and the one above end the Windows way.\r\nThis one does not.\n",
    "CLAUDE.md": b"\xef\xbb\xbfA note for Claude, with a mark at its start and no line end at its end.",
    "LICENSE": b"A made-up licence.\n",
    "build.ps1": b"# a made-up build step\r\n",
    ".claude-plugin/marketplace.json": b'{ "name": "made-up", "plugins": [{ "name": "cope", "source": "./plugin" }] }\n',
    "plugin/.claude-plugin/plugin.json": b'{ "name": "cope" }\n',
    "plugin/commands/cope.md": b"Seat the Orc.\n",
    "playbooks/runner/build/builder.md": b"# Builder\n",
    "playbooks/charting/charter.md": b"# Charter\n",
    "playbooks/grilling/griller.md": b"# Griller\n",
    "workbooks/rust/entries/one.md": b"An entry.\n",
    "tools/okf/check.py": b"# a tool\n",
    "tools/install/install.json": INSTALL_JSON,
    "tools/pack/pack.py": b"# the made-up repository's own pack step\n",
    "defaults.template.json": b'{ "cards": "map" }\n',
    "map/card.md": b"---\ntype: Spec\n---\n\nThe words of the card.\n",
    "map/gate/specs/a card with spaces.md": b"Another card.\n\n\n",
    "gate/Cargo.toml": b'[package]\nname = "gate"\n',
    "gate/Cargo.lock": b"# a lock file\n",
    "gate/build.rs": b"fn main() {}\n",
    "gate/src/main.rs": b"fn main() {\r\n    println!(\"started\");\r\n}\r\n",
    "gate/src/bin/helper.rs": b"fn main() {}\n",
    "gate/web/page.html": b"<html></html>\n",
    "gate/web/picture.bin": b"\x80\x81\xfe\xff\x00\x90 not text \x00\x00\r\n\n\r",
    "gate/tests/settings.rs": b"#[test]\nfn reads_the_settings() {}\n",
    "gate/tests/playbook/role.md": b"# A role of the test PlayBook\n",
    "gate/README.md": b"# The Gate\n",
}
# What is in the made-up repository and is not to ship. Git holds each of these.
LEFT_OUT_HELD = {
    "plugin/.mcp.json": b'{ "mcpServers": { "cope": { "command": "C:/somewhere/gate.exe", "args": ["orc"] } } }\n',
    "tools/pack/forms.txt": LIST.encode("utf-8"),
    ".cope/settings.json": b"{}\n",
    ".cope/target-main/release/cope-gate.exe": b"a build output that git holds\n",
    ".beads/issues.jsonl": b"{}\n",
    ".beads.gate.lock": b"",
    "research/notes.md": b"Research.\n",
    "reviews/one.md": b"A review.\n",
    "spike/try.rs": b"fn main() {}\n",
    "wayfinder/route.md": b"The route.\n",
    "gate/notes.md": b"Notes beside the Gate's source.\n",
    "gate/benches/b.rs": b"fn main() {}\n",
    "NOTES.md": b"Notes at the top.\n",
    ".gitignore": b"*.tmp\ngate/target/\n",
}
# Git ignores these: the Gate's build output and a scratch file.
LEFT_OUT_IGNORED = {
    "gate/target/release/cope-gate.exe": b"a build output\n",
    "gate/target/release/build/out.txt": b"more build output\n",
    "map/scratch.tmp": b"scratch\n",
}
# Git does not hold these and does not ignore them, and each is in a place that ships.
LEFT_OUT_NEW = {
    "map/new-card.md": b"A card git does not hold.\n",
    "tools/new-tool.py": b"# a tool git does not hold\n",
    "plugin/new.md": b"A file git does not hold.\n",
}


def tree(folder):
    """Every file under the folder: {its path from the folder, with forward slashes: its bytes}."""
    out = {}
    for at, _, names in os.walk(folder):
        for name in names:
            whole = os.path.join(at, name)
            with open(whole, "rb") as f:
                out[os.path.relpath(whole, folder).replace(os.sep, "/")] = f.read()
    return out


class PackStep(unittest.TestCase):
    def setUp(self):
        self.top = tempfile.mkdtemp(prefix="pack-test-")
        self.addCleanup(remove_for_real, self.top)
        self.repo = os.path.join(self.top, "made up repository")
        self.list = os.path.join(self.repo, "tools", "pack", "forms.txt")
        self.out = os.path.join(self.top, "out folder")
        os.mkdir(self.out)
        for files in (SHIPS, LEFT_OUT_HELD, LEFT_OUT_IGNORED):
            for path, data in files.items():
                self.write(path, data)
        self.git("init", "-q")
        self.git("add", "-A")
        for path, data in LEFT_OUT_NEW.items():
            self.write(path, data)
        self.gate = os.path.join(self.top, "stand-in-gate.exe")
        with open(self.gate, "wb") as f:
            f.write(GATE)

    def git(self, *args):
        done = subprocess.run(["git", "-C", self.repo, "-c", "core.autocrlf=false", *args],
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        self.assertEqual(done.returncode, 0, done.stdout.decode("utf-8", "replace"))

    def write(self, path, data):
        whole = os.path.join(self.repo, *path.split("/"))
        os.makedirs(os.path.dirname(whole), exist_ok=True)
        with open(whole, "wb") as f:
            f.write(data)

    def pack(self, *more):
        """Runs the pack step on the made-up repository; gives the ending code and what it printed, line by line."""
        done = subprocess.run(
            [sys.executable, "-B", PACK, "--out", self.out, "--repository", self.repo, "--list", self.list, *more],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        return done.returncode, done.stdout.decode("utf-8").splitlines()

    def packed(self, *more):
        """Packs with the stand-in Gate, sees the code is 0, and unpacks the zip into a folder whose name holds a
        space; gives that folder."""
        code, _ = self.pack("--gate", self.gate, *more)
        self.assertEqual(code, 0)
        unpacked = os.path.join(self.top, "un packed folder")
        with zipfile.ZipFile(os.path.join(self.out, TOP + ".zip")) as z:
            z.extractall(unpacked)
        return unpacked

    def in_out(self):
        return sorted(os.listdir(self.out)) if os.path.isdir(self.out) else []


class WithNothingPlanted(PackStep):
    def test_one_folder_and_one_zip_are_made(self):
        self.packed()
        self.assertEqual(self.in_out(), ["COPE", "COPE.zip"])
        self.assertTrue(os.path.isdir(os.path.join(self.out, "COPE")))
        self.assertTrue(zipfile.is_zipfile(os.path.join(self.out, "COPE.zip")))

    def test_the_zip_is_a_zip_of_the_folder(self):
        unpacked = self.packed()
        self.assertEqual(tree(os.path.join(unpacked, "COPE")), tree(os.path.join(self.out, "COPE")))

    def test_unpacked_the_zip_has_one_top_folder(self):
        unpacked = self.packed()
        self.assertEqual(os.listdir(unpacked), ["COPE"])
        self.assertTrue(os.path.isdir(os.path.join(unpacked, "COPE")))

    def test_the_top_level_the_plugins_folder_and_the_gates_folder_hold_exactly_what_was_to_ship(self):
        top = os.path.join(self.packed(), "COPE")
        self.assertEqual(sorted(os.listdir(top)), sorted([
            "README.md", "CLAUDE.md", "LICENSE", "build.ps1", ".claude-plugin", "plugin", "playbooks", "workbooks",
            "tools", "defaults.template.json", "map", "gate", "programs"]))
        self.assertEqual(sorted(os.listdir(os.path.join(top, "plugin"))), [".claude-plugin", "commands"])
        self.assertEqual(sorted(os.listdir(os.path.join(top, "plugin", ".claude-plugin"))), ["plugin.json"])
        self.assertEqual(sorted(os.listdir(os.path.join(top, "plugin", "commands"))), ["cope.md"])
        self.assertEqual(sorted(os.listdir(os.path.join(top, "gate"))),
                         ["Cargo.lock", "Cargo.toml", "README.md", "build.rs", "src", "tests", "web"])

    def test_each_left_out_thing_is_in_the_repository_and_none_is_in_the_zip(self):
        self.packed()
        with zipfile.ZipFile(os.path.join(self.out, "COPE.zip")) as z:
            in_zip = [name for name in z.namelist() if not name.endswith("/")]
        self.assertTrue(os.path.isdir(os.path.join(self.repo, ".git")))
        self.assertFalse(any(name.startswith("COPE/.git/") for name in in_zip))
        held = subprocess.run(["git", "-C", self.repo, "ls-files"], stdout=subprocess.PIPE).stdout.decode().split("\n")
        for files, git_holds_it in ((LEFT_OUT_HELD, True), (LEFT_OUT_IGNORED, False), (LEFT_OUT_NEW, False)):
            for path in files:
                with self.subTest(path=path):
                    self.assertTrue(os.path.isfile(os.path.join(self.repo, *path.split("/"))))
                    self.assertEqual(path in held, git_holds_it)
                    self.assertNotIn("COPE/" + path, in_zip)
        # And nothing else is in it: the files to ship and the Gate, each under the one top folder.
        self.assertEqual(sorted(in_zip), sorted("COPE/" + path for path in list(SHIPS) + [GATE_PLACE]))

    def test_every_file_in_the_zip_is_byte_for_byte_the_repositorys(self):
        in_zip = tree(os.path.join(self.packed(), "COPE"))
        del in_zip[GATE_PLACE]
        self.assertEqual(in_zip, SHIPS)
        for path, data in in_zip.items():
            with open(os.path.join(self.repo, *path.split("/")), "rb") as f:
                self.assertEqual(data, f.read(), path)

    def test_the_gate_is_at_the_place_the_made_up_install_json_gives(self):
        in_zip = tree(os.path.join(self.packed(), "COPE"))
        self.assertEqual(in_zip["programs/the gate/made-up-gate.exe"], GATE)
        self.assertEqual([path for path, data in in_zip.items() if data == GATE], ["programs/the gate/made-up-gate.exe"])

    def test_the_gate_goes_where_another_install_json_gives(self):
        self.write("tools/install/install.json", b'{ "pieces": [{ "name": "gate", "place": "bin/g.exe", "is": "file" }] }')
        in_zip = tree(os.path.join(self.packed(), "COPE"))
        self.assertEqual(in_zip["bin/g.exe"], GATE)
        self.assertNotIn("programs/the gate/made-up-gate.exe", in_zip)

    def test_no_file_of_the_repository_is_rewritten(self):
        before = tree(self.repo)
        self.packed()
        self.assertEqual(tree(self.repo), before)
        with open(self.gate, "rb") as f:
            self.assertEqual(f.read(), GATE)

    def test_a_file_is_copied_as_it_stands_in_the_working_copy(self):
        self.write("map/card.md", b"Changed since git took it.\r\n")
        in_zip = tree(os.path.join(self.packed(), "COPE"))
        self.assertEqual(in_zip["map/card.md"], b"Changed since git took it.\r\n")


class WithAFormPlanted(PackStep):
    def search_prints(self, *more):
        done = subprocess.run(
            [sys.executable, "-B", PACK, "--search-only", "--repository", self.repo, "--list", self.list, *more],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        return done.stdout.decode("utf-8").splitlines()

    def test_a_form_in_a_card_ends_not_0_prints_the_file_and_line_and_makes_nothing(self):
        self.write("map/card.md", b"---\ntype: Spec\n---\n\nAgreed by Zorblat.\n")
        code, printed = self.pack("--gate", self.gate)
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, ["map/card.md:5: Zorblat"])
        self.assertEqual(printed, self.search_prints("--gate", self.gate))
        self.assertEqual(self.in_out(), [])

    def test_a_form_in_the_stand_in_gate_ends_not_0_prints_the_form_and_count_and_makes_nothing(self):
        with open(self.gate, "wb") as f:
            f.write(GATE + b"C:\\Users\\QuixV\\x\x00" + "at C:/Users/quixv/y".encode("utf-16-le"))
        code, printed = self.pack("--gate", self.gate)
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [f"{self.gate}: QuixV: 2 times"])
        self.assertEqual(printed, self.search_prints("--gate", self.gate))
        self.assertEqual(self.in_out(), [])

    def test_a_form_in_each_prints_both_and_makes_nothing(self):
        self.write("gate/src/main.rs", b"fn main() {}\n// kept in Glimmerhold\n")
        with open(self.gate, "wb") as f:
            f.write(GATE + b"\x00Plonk\x00")
        code, printed = self.pack("--gate", self.gate)
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, ["gate/src/main.rs:2: Glimmerhold", f"{self.gate}: Plonk: 1 times"])
        self.assertEqual(self.in_out(), [])

    def test_on_a_find_an_out_folder_that_was_not_there_is_not_made(self):
        self.out = os.path.join(self.top, "an out folder", "that is not there")
        self.write("map/card.md", b"by Zorblat\n")
        code, _ = self.pack("--gate", self.gate)
        self.assertNotEqual(code, 0)
        self.assertFalse(os.path.exists(os.path.join(self.top, "an out folder")))

    def test_with_nothing_planted_an_out_folder_that_was_not_there_is_made(self):
        self.out = os.path.join(self.top, "an out folder", "that is not there")
        self.packed()
        self.assertEqual(self.in_out(), ["COPE", "COPE.zip"])

    def test_a_form_in_a_file_that_does_not_ship_does_not_stop_the_pack(self):
        self.write("research/notes.md", b"by Zorblat\n")
        self.write("plugin/.mcp.json", b'{ "command": "C:/Users/QuixV/gate.exe" }\n')
        self.write("map/new-card.md", b"by Zorblat, and git does not hold it\n")
        self.packed()
        self.assertEqual(self.in_out(), ["COPE", "COPE.zip"])

    def test_the_licensors_name_passes(self):
        self.write("playbooks/runner/build/builder.md", b"Copyright (c) 2026 Zorblat Snarkle\n")
        in_zip = tree(os.path.join(self.packed(), "COPE"))
        self.assertEqual(in_zip["playbooks/runner/build/builder.md"], b"Copyright (c) 2026 Zorblat Snarkle\n")


# A stand-in for cargo, so that no test builds a Gate or needs Rust. It keeps a record of what it was called with,
# writes the bytes it was given as the built Gate under the target folder it was told, and ends with the code it was
# given. Asked for its 'metadata' it prints what it was given to say and nothing else, and ends with the code it was
# given for that. It keeps, for each call, the two settings of its environment that hand flags to the compiler.
# The pack step is told to run it in cargo's place with '--cargo'.
STAND_IN_CARGO = r'''
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
with open(os.path.join(here, "calls.json"), "a", encoding="utf-8") as f:
    f.write(json.dumps(args) + "\n")
with open(os.path.join(here, "flags.json"), "a", encoding="utf-8") as f:
    f.write(json.dumps([args[0], os.environ.get("CARGO_ENCODED_RUSTFLAGS"), os.environ.get("RUSTFLAGS")]) + "\n")
if args[0] == "metadata":
    with open(os.path.join(here, "metadata.txt"), encoding="utf-8") as f:
        sys.stdout.write(f.read())
    with open(os.path.join(here, "metadata-code.txt")) as f:
        sys.exit(int(f.read()))
print("stand-in cargo: Compiling")
built = os.path.join(here, "built.bin")
if os.path.isfile(built):
    to = os.path.join(args[args.index("--target-dir") + 1], "release", "cope-gate.exe")
    os.makedirs(os.path.dirname(to), exist_ok=True)
    with open(built, "rb") as f, open(to, "wb") as g:
        g.write(f.read())
with open(os.path.join(here, "code.txt")) as f:
    sys.exit(int(f.read()))
'''
BUILT = b"MZ\x90\x00 what the stand-in for cargo built \xff\xfe\x00" + "started".encode("utf-16-le")


class WithAStandInForCargo(PackStep):
    def setUp(self):
        super().setUp()
        self.cargo = os.path.join(self.top, "stand-in cargo")
        os.mkdir(self.cargo)
        with open(os.path.join(self.cargo, "cargo.py"), "w", encoding="utf-8") as f:
            f.write(STAND_IN_CARGO)
        self.cargo_gives(BUILT, 0)
        # What the stand-in says of the packages: the Gate's own, which has no source, and three that were fetched,
        # two of them into one folder. Every path is made up, and two hold a space.
        self.home_of_cargo = os.path.join(self.top, "made up cargo home")
        self.fetched = os.path.join(self.home_of_cargo, "registry", "src", "index.made-up-1f2e")
        self.fetched_elsewhere = os.path.join(self.top, "another place", "sources")
        self.cargo_says(json.dumps({"packages": [
            {"name": "gate", "source": None, "manifest_path": os.path.join(self.repo, "gate", "Cargo.toml")},
            {"name": "one", "source": "registry+https://made-up.example/index",
             "manifest_path": os.path.join(self.fetched, "one-1.0.0", "Cargo.toml")},
            {"name": "two", "source": "registry+https://made-up.example/index",
             "manifest_path": os.path.join(self.fetched, "two-0.2.0", "Cargo.toml")},
            {"name": "three", "source": "registry+https://made-up.example/other",
             "manifest_path": os.path.join(self.fetched_elsewhere, "three-3.0.0", "Cargo.toml")},
        ]}), 0)

    def cargo_says(self, metadata, code):
        with open(os.path.join(self.cargo, "metadata.txt"), "w", encoding="utf-8") as f:
            f.write(metadata)
        with open(os.path.join(self.cargo, "metadata-code.txt"), "w") as f:
            f.write(str(code))

    def flags(self, of="build"):
        """What each call of that kind was handed for the compiler: [(the encoded flags, the plain flags)]."""
        with open(os.path.join(self.cargo, "flags.json"), encoding="utf-8") as f:
            calls = [json.loads(line) for line in f.read().splitlines()]
        return [(encoded, plain) for kind, encoded, plain in calls if kind == of]

    def cargo_gives(self, built, code):
        at = os.path.join(self.cargo, "built.bin")
        if built is None:
            if os.path.exists(at):
                os.remove(at)
        else:
            with open(at, "wb") as f:
                f.write(built)
        with open(os.path.join(self.cargo, "code.txt"), "w") as f:
            f.write(str(code))

    def build_and_pack(self, *more, env=None):
        done = subprocess.run(
            [sys.executable, "-B", PACK, "--out", self.out, "--repository", self.repo, "--list", self.list,
             "--cargo", sys.executable, os.path.join(self.cargo, "cargo.py"), *more],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env,
        )
        return done.returncode, done.stdout.decode("utf-8").splitlines()

    def calls(self):
        at = os.path.join(self.cargo, "calls.json")
        if not os.path.exists(at):
            return []
        with open(at, encoding="utf-8") as f:
            return [json.loads(line) for line in f.read().splitlines()]

    def same(self, a, b):
        return os.path.normcase(os.path.realpath(a)) == os.path.normcase(os.path.realpath(b))


class TheBuild(WithAStandInForCargo):
    def test_cargo_is_called_once_to_build_the_gate_for_release_into_a_folder_of_its_own_under_cope(self):
        code, _ = self.build_and_pack()
        self.assertEqual(code, 0)
        calls = self.calls()
        self.assertEqual([call[0] for call in calls], ["metadata", "build"])  # asked where the crates are, then built
        args = calls[1]
        self.assertEqual([args[0], args[1], args[2], args[4]], ["build", "--release", "--manifest-path", "--target-dir"])
        self.assertEqual(len(args), 6)
        self.assertTrue(self.same(args[3], os.path.join(self.repo, "gate", "Cargo.toml")), args[3])
        self.assertTrue(self.same(args[5], os.path.join(self.repo, ".cope", "target-pack")), args[5])
        self.assertTrue(self.same(os.path.dirname(args[5]), os.path.join(self.repo, ".cope")), args[5])
        self.assertFalse(self.same(args[5], os.path.join(self.repo, "gate", "target")))
        self.assertFalse(self.same(args[5], os.path.join(self.repo, ".cope", "target-main")))

    def test_the_build_writes_nothing_in_the_gates_own_target_folder_or_in_target_main(self):
        before = tree(self.repo)
        code, _ = self.build_and_pack()
        self.assertEqual(code, 0)
        after = tree(self.repo)
        self.assertEqual(after.pop(".cope/target-pack/release/cope-gate.exe"), BUILT)
        self.assertEqual(after, before)

    def test_the_gate_that_was_built_is_the_gate_in_the_zip_at_its_place(self):
        code, _ = self.build_and_pack()
        self.assertEqual(code, 0)
        with zipfile.ZipFile(os.path.join(self.out, "COPE.zip")) as z:
            self.assertEqual(z.read("COPE/programs/the gate/made-up-gate.exe"), BUILT)
            self.assertEqual(sorted(n for n in z.namelist() if not n.endswith("/")),
                             sorted("COPE/" + path for path in list(SHIPS) + [GATE_PLACE]))
        self.assertEqual(self.in_out(), ["COPE", "COPE.zip"])

    def test_a_form_in_the_gate_that_was_built_ends_not_0_prints_the_form_and_count_and_makes_nothing(self):
        self.cargo_gives(BUILT + b"C:\\Users\\QuixV\\.cargo\\registry\x00/home/quixv/x\x00", 0)
        code, printed = self.build_and_pack()
        self.assertNotEqual(code, 0)
        self.assertEqual(len(printed), 1)
        where, _, rest = printed[0].partition(": ")
        self.assertTrue(self.same(where, os.path.join(self.repo, ".cope", "target-pack", "release", "cope-gate.exe")))
        self.assertEqual(rest, "QuixV: 2 times")
        self.assertEqual(self.in_out(), [])

    def test_a_form_in_a_card_is_found_when_the_gate_is_built_as_well(self):
        self.write("map/card.md", b"by Zorblat\n")
        code, printed = self.build_and_pack()
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, ["map/card.md:1: Zorblat"])
        self.assertEqual(self.in_out(), [])

    def test_a_build_that_fails_ends_not_0_and_makes_nothing(self):
        self.cargo_gives(BUILT, 101)
        code, printed = self.build_and_pack()
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])
        self.assertEqual(self.in_out(), [])

    def test_a_build_that_ends_with_0_and_made_no_gate_ends_not_0_and_makes_nothing(self):
        self.cargo_gives(None, 0)
        code, printed = self.build_and_pack()
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])
        self.assertEqual(self.in_out(), [])

    def test_a_gate_of_an_earlier_build_is_not_taken_for_this_builds(self):
        self.write(".cope/target-pack/release/cope-gate.exe", b"the Gate of an earlier build\n")
        self.cargo_gives(None, 0)
        code, printed = self.build_and_pack()
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])
        self.assertEqual(self.in_out(), [])

    def test_a_program_that_cannot_be_run_in_cargos_place_ends_not_0_and_makes_nothing(self):
        code, printed = self.pack("--cargo", os.path.join(self.top, "no-such-program.exe"))
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])
        self.assertEqual(self.in_out(), [])

    def test_what_the_build_prints_is_not_in_what_the_pack_step_prints(self):
        code, printed = self.build_and_pack()
        self.assertEqual(code, 0)
        self.assertFalse(any("stand-in cargo" in line for line in printed), printed)

    def test_with_a_ready_gate_named_nothing_is_built(self):
        code, _ = self.build_and_pack("--gate", self.gate)
        self.assertEqual(code, 0)
        self.assertEqual(self.calls(), [])
        self.assertFalse(os.path.exists(os.path.join(self.repo, ".cope", "target-pack")))
        with zipfile.ZipFile(os.path.join(self.out, "COPE.zip")) as z:
            self.assertEqual(z.read("COPE/programs/the gate/made-up-gate.exe"), GATE)


SEP = "\x1f"  # what stands between two flags in the setting that hands cargo its flags for the compiler, encoded


class TheBuildIsToldToShortenThePathsOfTheMachine(WithAStandInForCargo):
    """A release build can carry, in the text of its failure messages, the whole path of each source file it was
    built from: the folder cargo keeps fetched crates in, which is under the home folder, and the repository."""

    def remaps(self):
        return [f"--remap-path-prefix={self.fetched}=crates", f"--remap-path-prefix={self.fetched_elsewhere}=crates",
                f"--remap-path-prefix={self.repo}=COPE"]

    def without(self, *names):
        return {name: value for name, value in os.environ.items() if name.upper() not in names}

    def test_the_build_is_handed_one_flag_for_each_folder_cargo_keeps_fetched_crates_in_and_one_for_the_repository(self):
        code, _ = self.build_and_pack(env=self.without("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"))
        self.assertEqual(code, 0)
        (encoded, plain), = self.flags()
        self.assertEqual(encoded.split(SEP), self.remaps())
        self.assertIsNone(plain)

    def test_cargo_is_asked_for_the_packages_of_the_gates_own_build_file(self):
        code, _ = self.build_and_pack()
        self.assertEqual(code, 0)
        asked = self.calls()[0]
        self.assertEqual(asked[:4], ["metadata", "--format-version", "1", "--manifest-path"])
        self.assertTrue(self.same(asked[4], os.path.join(self.repo, "gate", "Cargo.toml")), asked[4])
        self.assertEqual(len(asked), 5)

    def test_the_paths_are_this_machines_at_the_time_another_place_gives_other_flags(self):
        self.fetched = os.path.join(self.top, "a second cargo home", "registry", "src", "index.other")
        self.cargo_says(json.dumps({"packages": [
            {"name": "one", "source": "registry+https://made-up.example/index",
             "manifest_path": os.path.join(self.fetched, "one-1.0.0", "Cargo.toml")}]}), 0)
        code, _ = self.build_and_pack(env=self.without("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"))
        self.assertEqual(code, 0)
        (encoded, _), = self.flags()
        self.assertEqual(encoded.split(SEP), [f"--remap-path-prefix={self.fetched}=crates",
                                              f"--remap-path-prefix={self.repo}=COPE"])

    def test_flags_the_environment_already_holds_are_kept_before_them(self):
        env = dict(self.without("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"), CARGO_ENCODED_RUSTFLAGS="--cfg" + SEP + "made_up")
        code, _ = self.build_and_pack(env=env)
        self.assertEqual(code, 0)
        (encoded, _), = self.flags()
        self.assertEqual(encoded.split(SEP), ["--cfg", "made_up"] + self.remaps())

    def test_plain_flags_the_environment_holds_are_kept_before_them_too(self):
        env = dict(self.without("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"), RUSTFLAGS=" --cfg  made_up ")
        code, _ = self.build_and_pack(env=env)
        self.assertEqual(code, 0)
        (encoded, _), = self.flags()
        self.assertEqual(encoded.split(SEP), ["--cfg", "made_up"] + self.remaps())

    def test_no_path_is_written_into_a_file_of_the_repository(self):
        before = tree(self.repo)
        code, _ = self.build_and_pack()
        self.assertEqual(code, 0)
        after = tree(self.repo)
        del after[".cope/target-pack/release/cope-gate.exe"]
        self.assertEqual(after, before)

    def test_where_cargo_cannot_say_where_the_crates_are_nothing_is_built_and_nothing_is_made(self):
        for name, (said, ends) in {"it ends with a code that is not 0": ("{}", 101), "it prints no JSON": ("not JSON", 0),
                                   "it names no packages": ('{"other": 1}', 0),
                                   "a package gives no place": ('{"packages": [{"source": "registry+x"}]}', 0)}.items():
            with self.subTest(cargo=name):
                self.cargo_says(said, ends)
                code, printed = self.build_and_pack()
                self.assertEqual(code, 2)
                self.assertEqual(printed, [])
                self.assertEqual(self.in_out(), [])
                self.assertNotIn("build", [call[0] for call in self.calls()])


class WhereThePackStepCannotGoOn(PackStep):
    def refused(self, *more):
        """Asserts the pack step ends with a code that is not 0, prints nothing and makes nothing."""
        code, printed = self.pack(*more)
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])
        self.assertEqual(self.in_out(), [])

    def test_a_folder_or_a_zip_of_an_earlier_run_is_not_written_over(self):
        self.packed()
        before = tree(self.out)
        self.write("map/card.md", b"Changed after the first run.\n")
        code, printed = self.pack("--gate", self.gate)
        self.assertNotEqual(code, 0)
        self.assertEqual(printed, [])
        self.assertEqual(tree(self.out), before)
        for left in ("COPE", "COPE.zip"):
            with self.subTest(left=left):
                gone = os.path.join(self.out, "COPE.zip" if left == "COPE" else "COPE")
                shutil.rmtree(gone) if os.path.isdir(gone) else os.remove(gone)
                code, printed = self.pack("--gate", self.gate)
                self.assertNotEqual(code, 0)
                self.assertEqual(self.in_out(), [left])
                shutil.rmtree(self.out)
                self.packed()

    def test_a_file_git_holds_that_is_not_in_the_working_copy_stops_the_pack(self):
        os.remove(os.path.join(self.repo, "gate", "build.rs"))
        self.refused("--gate", self.gate)

    def test_an_install_json_that_is_not_there_or_gives_the_gate_no_place_stops_the_pack(self):
        for data in [None, b"not json", b'{ "pieces": [] }', b'{ "pieces": [{ "name": "gate" }] }',
                     b'{ "pieces": [{ "name": "gate", "place": "../outside/g.exe" }] }',
                     b'{ "pieces": [{ "name": "gate", "place": "C:/outside/g.exe" }] }',
                     b'{ "pieces": [{ "name": "gate", "place": "/outside/g.exe" }] }',
                     b'{ "pieces": [{ "name": "gate", "place": "README.md" }] }']:
            with self.subTest(data=data):
                if data is None:
                    os.remove(os.path.join(self.repo, "tools", "install", "install.json"))
                    self.git("add", "-A")
                else:
                    self.write("tools/install/install.json", data)
                self.refused("--gate", self.gate)

    def test_a_gate_that_is_named_and_is_not_there_stops_the_pack(self):
        self.refused("--gate", os.path.join(self.top, "no-such-gate.exe"))

    def test_a_folder_that_cannot_be_finished_is_not_left_behind(self):
        # The Gate's place is under a file that ships, so the folder cannot be finished once it is begun.
        self.write("tools/install/install.json", b'{ "pieces": [{ "name": "gate", "place": "README.md/g.exe" }] }')
        self.refused("--gate", self.gate)

    def test_the_pack_step_takes_the_whole_ship_list_and_only_what_git_holds(self):
        self.refused("--gate", self.gate, "--only", "map")
        self.refused("--gate", self.gate, "--with-new-files")
        self.refused("--gate", self.gate, "--search-only")


# Every place that must hold a file for the folder to be whole, and the places that are left empty with it when its
# files are taken away (the marketplace file is the one file of its folder in the made-up repository).
MUST_HOLD = {
    "README.md": [], "CLAUDE.md": [], "LICENSE": [], "build.ps1": [],
    ".claude-plugin": [".claude-plugin/marketplace.json"], ".claude-plugin/marketplace.json": [".claude-plugin"],
    "plugin": ["plugin/.claude-plugin/plugin.json", "plugin/commands/cope.md"],
    "plugin/.claude-plugin/plugin.json": [], "plugin/commands/cope.md": [],
    "playbooks": ["playbooks/runner", "playbooks/charting", "playbooks/grilling"],
    "playbooks/runner": [], "playbooks/charting": [], "playbooks/grilling": [],
    "workbooks": [], "tools": [], "defaults.template.json": [], "map": [],
    "gate/Cargo.toml": [], "gate/Cargo.lock": [], "gate/build.rs": [], "gate/src": [], "gate/web": [],
    "gate/tests": [], "gate/README.md": [],
}
NOTHING_AT = "pack.py: nothing to ship is at "


class WhereAPlaceOnTheShipListIsEmpty(PackStep):
    def take_away(self, place):
        """Takes every file that ships at or under the place out of the repository and out of git."""
        for path in SHIPS:
            if path == place or path.startswith(place + "/"):
                os.remove(os.path.join(self.repo, *path.split("/")))
        self.git("add", "-u")  # git lets go of them, and takes up no file it did not hold

    def stopped_naming(self, places):
        """Asserts the pack step ends with 2, prints nothing, makes nothing, and names exactly these places."""
        done = subprocess.run(
            [sys.executable, "-B", PACK, "--out", self.out, "--repository", self.repo, "--list", self.list,
             "--gate", self.gate], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(done.returncode, 2)
        self.assertEqual(done.stdout, b"")
        self.assertEqual(self.in_out(), [])
        said = done.stderr.decode("utf-8").splitlines()
        self.assertEqual(sorted(line[len(NOTHING_AT):] for line in said if line.startswith(NOTHING_AT)), sorted(places))

    def test_each_place_taken_away_in_turn_stops_the_pack_and_is_named(self):
        for place, with_it in MUST_HOLD.items():
            with self.subTest(place=place):
                kept = {path: data for path, data in SHIPS.items() if path == place or path.startswith(place + "/")}
                self.assertTrue(kept)
                self.take_away(place)
                try:
                    self.stopped_naming([place] + with_it)
                finally:
                    for path, data in kept.items():
                        self.write(path, data)
                        self.git("add", "--", path)

    def test_several_places_taken_away_at_once_are_each_named(self):
        for place in ["README.md", "map", "gate/Cargo.lock", "playbooks/grilling"]:
            self.take_away(place)
        self.stopped_naming(["README.md", "map", "gate/Cargo.lock", "playbooks/grilling"])

    def test_a_repository_that_holds_none_of_them_names_every_place(self):
        for path in SHIPS:
            os.remove(os.path.join(self.repo, *path.split("/")))
        self.git("add", "-u")
        self.stopped_naming(list(MUST_HOLD))

    def test_a_file_that_never_ships_or_that_git_does_not_hold_does_not_fill_a_place(self):
        # The server file, which git holds, and 'plugin/new.md', which it does not, are still under 'plugin'.
        self.take_away("plugin")
        self.assertTrue(os.path.isfile(os.path.join(self.repo, "plugin", ".mcp.json")))
        self.assertTrue(os.path.isfile(os.path.join(self.repo, "plugin", "new.md")))
        self.stopped_naming(["plugin", "plugin/.claude-plugin/plugin.json", "plugin/commands/cope.md"])

    def test_with_every_place_filled_no_place_is_named(self):
        done = subprocess.run(
            [sys.executable, "-B", PACK, "--out", self.out, "--repository", self.repo, "--list", self.list,
             "--gate", self.gate], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(done.returncode, 0)
        self.assertNotIn(NOTHING_AT.encode(), done.stderr)


class TheGateMustBeAProgram(WithAStandInForCargo):
    NOT_PROGRAMS = {"an empty file": b"", "a text file": b"This is not a program.\n", "one byte": b"M",
                    "a zip": b"PK\x03\x04 and more"}

    def stopped_saying(self, what, *more):
        done = subprocess.run(
            [sys.executable, "-B", PACK, "--out", self.out, "--repository", self.repo, "--list", self.list, *more],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual(done.returncode, 2)
        self.assertEqual(done.stdout, b"")
        self.assertEqual(self.in_out(), [])
        self.assertIn(what, done.stderr.decode("utf-8"))

    def test_a_gate_named_that_is_not_a_program_is_refused(self):
        for name, data in self.NOT_PROGRAMS.items():
            with self.subTest(gate=name):
                with open(self.gate, "wb") as f:
                    f.write(data)
                self.stopped_saying("is not a program for Windows", "--gate", self.gate)
        self.assertEqual(self.calls(), [])

    def test_a_gate_built_that_is_not_a_program_is_refused(self):
        for name, data in self.NOT_PROGRAMS.items():
            with self.subTest(gate=name):
                self.cargo_gives(data, 0)
                self.stopped_saying("is not a program for Windows",
                                    "--cargo", sys.executable, os.path.join(self.cargo, "cargo.py"))

    def test_the_stand_in_gates_of_these_tests_begin_as_a_program_does(self):
        self.assertEqual((GATE[:2], BUILT[:2]), (b"MZ", b"MZ"))


class TheNamesThatNeverShip(PackStep):
    def held_as(self, path, new_name):
        """Has git hold the file under a name that differs from its own only in letter case; gives the new path."""
        new = path.rsplit("/", 1)[0] + "/" + new_name
        self.assertEqual(new.lower(), path.lower())
        self.assertNotEqual(new, path)
        self.git("rm", "-q", "-f", "--cached", "--", path)
        os.rename(os.path.join(self.repo, *path.split("/")), os.path.join(self.repo, *new.split("/")))
        self.git("add", "--", new)
        held = subprocess.run(["git", "-C", self.repo, "ls-files"], stdout=subprocess.PIPE).stdout.decode().split("\n")
        self.assertIn(new, held)
        self.assertNotIn(path, held)
        return new

    def ships_only_what_was_to_ship(self):
        self.packed("--list", self.list)
        with zipfile.ZipFile(os.path.join(self.out, "COPE.zip")) as z:
            in_zip = [name for name in z.namelist() if not name.endswith("/")]
        self.assertEqual(sorted(in_zip), sorted("COPE/" + path for path in list(SHIPS) + [GATE_PLACE]))

    def test_the_server_file_held_in_another_letter_case_does_not_ship_and_is_not_searched(self):
        self.write("plugin/.mcp.json", b'{ "command": "C:/Users/QuixV/Documents/Plonk/gate.exe" }\n')
        self.held_as("plugin/.mcp.json", ".MCP.json")
        self.ships_only_what_was_to_ship()

    def test_the_list_held_in_another_letter_case_does_not_ship_and_is_not_searched(self):
        # The list that is used is a copy kept outside the repository, so only its name keeps the one inside out.
        self.held_as("tools/pack/forms.txt", "Forms.TXT")
        self.list = os.path.join(self.top, "the list.txt")
        with open(self.list, "w", encoding="utf-8", newline="") as f:
            f.write(LIST)
        self.ships_only_what_was_to_ship()


class TheOutFolder(PackStep):
    def refused_and_the_repository_is_as_it_was(self, out):
        before = tree(self.repo)
        self.out = out
        code, printed = self.pack("--gate", self.gate)
        self.assertEqual(code, 2)
        self.assertEqual(printed, [])
        self.assertEqual(tree(self.repo), before)

    def test_the_repository_itself_is_refused(self):
        self.refused_and_the_repository_is_as_it_was(self.repo)

    def test_the_repository_named_another_way_is_refused(self):
        self.refused_and_the_repository_is_as_it_was(os.path.join(self.repo, "map", ".."))
        self.refused_and_the_repository_is_as_it_was(self.repo + os.sep)

    def test_a_folder_inside_the_repository_is_refused_and_is_not_made(self):
        for inside in [["dist"], ["map"], ["map", "gate", "not there yet"], ["gate", "target"], [".copeish"]]:
            with self.subTest(inside=inside):
                self.refused_and_the_repository_is_as_it_was(os.path.join(self.repo, *inside))

    def test_a_folder_under_the_repositorys_cope_folder_is_allowed(self):
        self.out = os.path.join(self.repo, ".cope", "packed")
        self.packed()
        self.assertEqual(self.in_out(), ["COPE", "COPE.zip"])

    def test_a_folder_beside_the_repository_whose_name_begins_as_its_does_is_allowed(self):
        self.out = self.repo + " out"
        self.packed()
        self.assertEqual(self.in_out(), ["COPE", "COPE.zip"])


class TheTempFolders(unittest.TestCase):
    def test_a_test_of_each_class_leaves_no_temp_folder_behind(self):
        for base in (Repository, PackStep):
            with self.subTest(base=base.__name__):
                seen = []

                class Probe(base):
                    def runTest(self):
                        # Git's own files of the made-up repository are marked read-only; so is this one.
                        marked = os.path.join(self.repo, "marked read-only.txt")
                        with open(marked, "w") as f:
                            f.write("kept\n")
                        os.chmod(marked, stat.S_IREAD)
                        seen.append(self.top)

                result = unittest.TestResult()
                Probe().run(result)
                try:
                    self.assertEqual((result.errors, result.failures), ([], []))
                    self.assertEqual(len(seen), 1)
                    self.assertFalse(os.path.exists(seen[0]), seen[0])
                finally:
                    for top in seen:  # so that this test itself leaves nothing where it fails
                        for at, _, names in os.walk(top):
                            for name in names:
                                os.chmod(os.path.join(at, name), stat.S_IWRITE)
                        shutil.rmtree(top, True)


if __name__ == "__main__":
    unittest.main()
