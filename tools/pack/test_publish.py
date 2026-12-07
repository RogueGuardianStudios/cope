# Tests of the publish step, 'python tools/pack/publish.py --into <folder>'.
#
# Every test of the first part makes its own made-up git repository in a temporary folder, with a made-up list of
# forms and a made-up git identity, given through a made-up home folder: the real home folder's git settings are not
# read. publish.py is run as a program, and what it prints, the code it ends with and what the folder then holds are
# the only things looked at. No test pushes, and none builds a Gate. The name, the account, the folders and the email
# are the made-up ones of test_pack.py. None of the real forms is in this file.
#
# The last part reads the real repository, the one this file is in, and runs nothing on it but git's own listing.
#
#   python -B tools/pack/test_publish.py
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import publish  # noqa: E402
from test_pack import LEFT_OUT_HELD, LEFT_OUT_IGNORED, LEFT_OUT_NEW, SHIPS, remove_for_real, tree  # noqa: E402

PUBLISH = os.path.join(HERE, "publish.py")
REPOSITORY = os.path.dirname(os.path.dirname(HERE))

VERSION = "9.8.7"
NAME, EMAIL = "A Made-up Maker", "maker@made-up.example"
# What ships from the made-up repository: test_pack's, with a build file that gives a version.
SHIPPED = dict(SHIPS, **{"gate/Cargo.toml": f'[package]\nname = "gate"\nversion = "{VERSION}"\n\n[dependencies]\nversion = "1"\n'.encode()})
WRITTEN = {
    ".gitignore": b"/bin/\n/gate/target/\n/plugin/.mcp.json\n",
    ".cope-public-clone": f"COPE {VERSION}\nThis file marks the public clone of COPE. The note for Claude, CLAUDE.md, looks for it.\n".encode(),
}
PUBLISHED = dict(SHIPPED, **WRITTEN)


class Publish(unittest.TestCase):
    def setUp(self):
        self.top = tempfile.mkdtemp(prefix="publish-test-")
        self.addCleanup(remove_for_real, self.top)
        self.repo = os.path.join(self.top, "made up repository")
        self.list = os.path.join(self.repo, "tools", "pack", "forms.txt")
        self.into = os.path.join(self.top, "the public folder")
        self.home = os.path.join(self.top, "made up home")
        os.mkdir(self.home)
        self.identity(NAME, EMAIL)
        for files in (SHIPPED, LEFT_OUT_HELD, LEFT_OUT_IGNORED, {"AGENTS.md": b"A note for another program.\n"}):
            for path, data in files.items():
                self.write(path, data)
        self.git(self.repo, "init", "-q")
        self.git(self.repo, "add", "-A")
        for path, data in LEFT_OUT_NEW.items():
            self.write(path, data)

    def identity(self, name, email):
        """Writes the made-up home's git settings: the identity, and no other."""
        lines = ["[user]"] + [f"\t{key} = {value}" for key, value in (("name", name), ("email", email)) if value]
        with open(os.path.join(self.home, ".gitconfig"), "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(lines) + "\n")

    def env(self):
        env = dict(os.environ, HOME=self.home, USERPROFILE=self.home, GIT_CONFIG_NOSYSTEM="1",
                   GIT_CONFIG_GLOBAL=os.path.join(self.home, ".gitconfig"))
        for name in list(env):
            if name.upper().startswith(("GIT_AUTHOR_", "GIT_COMMITTER_")) or name.upper() == "EMAIL":
                del env[name]
        return env

    def git(self, folder, *args, code=0):
        done = subprocess.run(["git", "-C", folder, "-c", "core.autocrlf=false", *args],
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=self.env())
        said = done.stdout.decode("utf-8", "replace")
        if code is not None:
            self.assertEqual(done.returncode, code, said)
        return said.strip()

    def write(self, path, data, at=None):
        whole = os.path.join(at or self.repo, *path.split("/"))
        os.makedirs(os.path.dirname(whole), exist_ok=True)
        with open(whole, "wb") as f:
            f.write(data)

    def publish(self, *more):
        """Runs the publish step on the made-up repository; gives the ending code, what it printed line by line,
        and what it said beside that."""
        done = subprocess.run(
            [sys.executable, "-B", PUBLISH, "--into", self.into, "--repository", self.repo, "--list", self.list, *more],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=self.env())
        return done.returncode, done.stdout.decode("utf-8").splitlines(), done.stderr.decode("utf-8")

    def published(self):
        code, printed, said = self.publish()
        self.assertEqual(code, 0, said)
        return printed

    def refused(self, code, says):
        """Asserts the step ends with this code, says this, and leaves the folder and the repository as they were."""
        before, there = tree(self.repo), (tree(self.into) if os.path.isdir(self.into) else None)
        got, printed, said = self.publish()
        self.assertEqual(got, code, said)
        self.assertIn(says, said)
        self.assertEqual(tree(self.repo), before)
        self.assertEqual(tree(self.into) if os.path.isdir(self.into) else None, there)
        return printed


class WithNothingPlanted(Publish):
    def test_the_folder_holds_one_commit_with_no_parent(self):
        self.published()
        self.assertEqual(len(self.git(self.into, "rev-list", "--all").split()), 1)
        self.assertEqual(self.git(self.into, "log", "--format=%P"), "")

    def test_the_commit_is_by_the_made_up_identity_with_the_message_cope_and_the_version(self):
        self.published()
        self.assertEqual(self.git(self.into, "log", "--format=%an|%ae|%cn|%ce|%B").strip(),
                         f"{NAME}|{EMAIL}|{NAME}|{EMAIL}|COPE {VERSION}")

    def test_the_tag_of_the_version_points_at_the_commit(self):
        self.published()
        self.assertEqual(self.git(self.into, "tag", "--list"), f"v{VERSION}")
        self.assertEqual(self.git(self.into, "rev-parse", f"v{VERSION}^{{commit}}"), self.git(self.into, "rev-parse", "HEAD"))

    def test_the_version_is_the_one_under_package_in_the_gates_build_file(self):
        self.assertEqual(publish.version_of(self.repo), VERSION)

    def test_the_folder_holds_the_ship_list_and_the_two_written_files_byte_for_byte_and_nothing_else(self):
        self.published()
        self.assertEqual({path: data for path, data in tree(self.into).items() if not path.startswith(".git/")}, PUBLISHED)
        self.assertEqual(sorted(self.git(self.into, "-c", "core.quotepath=false", "ls-files").split("\n")), sorted(PUBLISHED))
        self.assertEqual(self.git(self.into, "status", "--porcelain"), "")

    def test_git_holds_each_file_as_it_stands_line_ends_and_all(self):
        self.published()
        for path in ("README.md", "gate/src/main.rs", "gate/web/picture.bin", "CLAUDE.md"):
            done = subprocess.run(["git", "-C", self.into, "cat-file", "blob", "HEAD:" + path], stdout=subprocess.PIPE)
            self.assertEqual(done.stdout, SHIPPED[path], path)

    def test_no_gate_no_note_for_another_program_and_nothing_that_never_ships_is_in_it(self):
        self.published()
        held = self.git(self.into, "ls-files").split("\n")
        self.assertFalse([path for path in held if path.startswith("bin/") or path.endswith(".exe")])
        for path in ["AGENTS.md", *LEFT_OUT_HELD, *LEFT_OUT_IGNORED, *LEFT_OUT_NEW]:
            if path != ".gitignore":  # the made-up repository's own is left out; the public one is written
                self.assertNotIn(path, held)
        self.assertNotEqual(WRITTEN[".gitignore"], LEFT_OUT_HELD[".gitignore"])

    def test_the_public_gitignore_leaves_out_a_built_gate_the_build_folder_and_the_plugins_server_file(self):
        self.published()
        for path in ("bin/cope-gate.exe", "gate/target/release/x", "plugin/.mcp.json"):
            self.write(path, b"made by a build or an install\n", at=self.into)
            self.git(self.into, "check-ignore", "-q", path)
        self.assertEqual(self.git(self.into, "status", "--porcelain"), "")

    def test_no_file_of_the_repository_is_changed_and_it_gains_no_commit(self):
        before = tree(self.repo)
        self.published()
        self.assertEqual(tree(self.repo), before)

    def test_it_prints_the_folder_the_commit_and_the_tag_and_that_nothing_was_pushed(self):
        printed = self.published()
        self.assertEqual(printed[0], self.into)
        self.assertTrue(printed[1].startswith("commit " + self.git(self.into, "rev-parse", "HEAD")), printed)
        self.assertEqual(printed[2:], [f"tag v{VERSION}", "Nothing was pushed."])
        self.assertEqual(self.git(self.into, "remote"), "")

    def test_a_folder_that_is_there_and_empty_is_published_into(self):
        os.mkdir(self.into)
        self.published()
        self.assertEqual(self.git(self.into, "log", "--format=%s"), f"COPE {VERSION}")

    def test_a_fresh_clone_of_an_empty_repo_is_published_into_and_the_repo_it_came_from_stays_empty(self):
        bare = os.path.join(self.top, "the remote.git")
        subprocess.run(["git", "init", "-q", "--bare", bare], check=True, env=self.env())
        subprocess.run(["git", "clone", "-q", bare, self.into], check=True, env=self.env(), stderr=subprocess.DEVNULL)
        self.published()
        self.assertEqual(self.git(self.into, "log", "--format=%s"), f"COPE {VERSION}")
        self.assertEqual(self.git(self.into, "remote"), "origin")  # the clone's own, and no other
        self.assertEqual(self.git(bare, "for-each-ref"), "")  # nothing was pushed

    def test_a_file_changed_since_git_took_it_is_published_as_it_stands_in_the_working_copy(self):
        self.write("map/card.md", b"Changed since git took it.\r\n")
        self.published()
        with open(os.path.join(self.into, "map", "card.md"), "rb") as f:
            self.assertEqual(f.read(), b"Changed since git took it.\r\n")


class WhereItRefuses(Publish):
    def test_a_form_in_a_file_that_ships_ends_with_1_prints_the_file_and_line_and_writes_nothing(self):
        self.write("map/card.md", b"---\ntype: Spec\n---\n\nAgreed by Zorblat.\n")
        printed = self.refused(1, "Nothing that holds a form may be published")
        self.assertEqual(printed, ["map/card.md:5: Zorblat"])
        self.assertFalse(os.path.exists(self.into))

    def test_a_form_in_a_comment_and_in_a_tests_data_is_found_too(self):
        self.write("gate/src/main.rs", b"fn main() {}\n// kept in Glimmerhold\n")
        self.write("gate/tests/settings.rs", b"let at = \"C:/Users/QuixV/x\";\n")
        printed = self.refused(1, "2 finds")
        self.assertEqual(printed, ["gate/src/main.rs:2: Glimmerhold", "gate/tests/settings.rs:1: QuixV"])

    def test_a_form_in_either_file_the_step_writes_itself_is_found(self):
        with open(self.list, "a", encoding="utf-8") as f:
            f.write("other-folder: mcp\nother-folder: marks\n")
        printed = self.refused(1, "2 finds")
        self.assertEqual(printed, [".gitignore:3: mcp", ".cope-public-clone:2: marks"])

    def test_a_form_in_a_file_that_does_not_ship_does_not_stop_it(self):
        self.write("research/notes.md", b"by Zorblat\n")
        self.write("AGENTS.md", b"by Zorblat\n")
        self.published()

    def test_with_no_list_of_forms_it_ends_with_2(self):
        os.remove(self.list)
        self.refused(2, "the list of forms cannot be read")
        self.assertFalse(os.path.exists(self.into))

    def test_with_no_name_or_no_email_in_the_git_identity_it_ends_with_2_and_makes_none_up(self):
        for name, email, lacks in ((None, EMAIL, "no name"), (NAME, None, "no email")):
            with self.subTest(lacks=lacks):
                self.identity(name, email)
                self.refused(2, f"git identity holds {lacks}")
                self.assertFalse(os.path.exists(self.into))

    def test_a_folder_that_holds_a_commit_is_refused(self):
        self.published()
        self.refused(2, "holds files of its own")
        # And one that holds a commit and no file.
        for name in os.listdir(self.into):
            if name != ".git":
                remove_for_real(os.path.join(self.into, name)) if os.path.isdir(os.path.join(self.into, name)) else os.remove(os.path.join(self.into, name))
        self.refused(2, "already holds a commit")
        self.assertEqual(len(self.git(self.into, "rev-list", "--all").split()), 1)

    def test_a_folder_that_holds_a_file_of_its_own_is_refused(self):
        self.write("notes.txt", b"the person's own\n", at=self.into)
        self.refused(2, "holds files of its own (notes.txt)")

    def test_the_repository_and_a_folder_in_it_are_refused(self):
        for into in (self.repo, os.path.join(self.repo, "out"), os.path.join(self.repo, ".cope", "out")):
            with self.subTest(into=into):
                self.into = into
                self.refused(2, "is the repository or is in it")

    def test_a_file_git_holds_that_is_not_in_the_working_copy_stops_it(self):
        os.remove(os.path.join(self.repo, "map", "card.md"))
        self.refused(2, "git holds map/card.md and it is not in the working copy")

    def test_a_place_the_folder_must_hold_with_nothing_at_it_stops_it_and_is_named(self):
        os.remove(os.path.join(self.repo, "LICENSE"))
        self.git(self.repo, "add", "-u")
        self.refused(2, "publish.py: nothing to ship is at LICENSE")

    def test_a_build_file_with_no_version_stops_it(self):
        self.write("gate/Cargo.toml", b'[package]\nname = "gate"\n\n[dependencies]\nversion = "1"\n')
        self.refused(2, "gives no version under [package]")

    def test_a_marker_in_the_repository_itself_stops_it(self):
        self.write(".cope-public-clone", b"it should not be here\n")
        self.refused(2, "it is the public clone's alone")


def read(*path):
    with open(os.path.join(REPOSITORY, *path), encoding="utf-8-sig") as f:
        return f.read()


class TheRealRepository(unittest.TestCase):
    """What holds of the repository this file is in. Nothing is run on it but git's own listing."""

    def git_holds(self, path):
        done = subprocess.run(["git", "-C", REPOSITORY, "ls-files", "--", path], stdout=subprocess.PIPE)
        return bool(done.stdout.strip())

    def test_the_repository_holds_no_marker_of_the_public_clone(self):
        self.assertFalse(os.path.lexists(os.path.join(REPOSITORY, publish.MARKER_NAME)))
        self.assertFalse(self.git_holds(publish.MARKER_NAME))

    def test_the_note_for_claude_names_the_marker_the_publish_step_writes(self):
        self.assertIn(f"`{publish.MARKER_NAME}`", read("CLAUDE.md"))

    def test_the_licence_and_the_build_step_are_on_the_ship_list_and_the_note_for_another_program_is_not(self):
        import pack
        for place in ("LICENSE", "build.ps1"):
            self.assertIn(place, pack.PLACES)
            self.assertIn(place, pack.MUST_HOLD)
            self.assertTrue(os.path.isfile(os.path.join(REPOSITORY, place)), place)
        self.assertNotIn("AGENTS.md", pack.PLACES)

    def test_the_public_gitignore_holds_the_three_lines_and_no_other(self):
        self.assertEqual(publish.IGNORE_TEXT.split("\n"), ["/bin/", "/gate/target/", "/plugin/.mcp.json", ""])

    def test_the_repositorys_own_gitignore_leaves_out_bin(self):
        if not os.path.isfile(os.path.join(REPOSITORY, publish.MARKER_NAME)):  # in the public clone the three lines do
            self.assertIn("/bin/", read(".gitignore").split("\n"))

    def test_the_version_is_one_string_in_its_four_places(self):
        version = publish.version_of(REPOSITORY)
        self.assertRegex(version, r"^\d+\.\d+\.\d+$")
        lock = re.search(r'\[\[package\]\]\nname = "cope-gate"\nversion = "([^"]+)"', read("gate", "Cargo.lock").replace("\r\n", "\n"))
        self.assertEqual(lock and lock.group(1), version)
        self.assertEqual(json.loads(read("plugin", ".claude-plugin", "plugin.json"))["version"], version)
        readme = read("README.md")
        self.assertIn(f"COPE {version}", readme)
        said = set(re.findall(r"COPE (\d+\.\d+\.\d+)", readme))
        self.assertEqual(said, {version}, "the README names one version of COPE")


if __name__ == "__main__":
    unittest.main()
