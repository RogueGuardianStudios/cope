# The test of the pack step on the real repository: the one this file is in, with the real ship list, the real list
# of forms and a real release build of the Gate.
#
#   python -B tools/pack/test_release.py
#
# It needs cargo, git and the Gate's crates fetched, and it is slow: it takes two release builds of the Gate. The
# first is the pack step's own, into '.cope/target-pack' of the repository. The second is 'cargo build --release' in
# the Gate's folder of the unpacked zip, into the 'target' folder there.
#
# Everything it makes but the pack step's build is under one folder in the system's temp folder, which is removed
# when the tests end. Nothing is made at the top of the repository. The unpacked Gate is started only as 'version'
# and as 'install --look', each with a made-up home folder and a made-up PATH that holds no program: so the look
# runs no program of this machine and reads no file of the real home folder.
#
# None of the forms the search refuses is in this file: where the search finds one, what it printed is shown.
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import unittest
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
PACK = os.path.join(HERE, "pack.py")
REPOSITORY = os.path.dirname(os.path.dirname(HERE))

GATE = "bin/cope-gate.exe"  # where the Gate is in the folder that ships
VERSION_LINE = re.compile(r"\d+\.\d+\.\d+ [0-9a-f]+")  # '<version> <stamp>'


def remove_for_real(folder):
    """Removes the temp folder, and fails where it cannot. A file marked read-only is not removed on Windows until
    the mark is cleared: so the mark is cleared and the removal tried again."""
    def again(function, path, _):
        os.chmod(path, stat.S_IWRITE)
        function(path)
    if sys.version_info >= (3, 12):
        shutil.rmtree(folder, onexc=again)
    else:
        shutil.rmtree(folder, onerror=again)


def cargo():
    """The cargo program by its whole path: the one on the PATH, or the one where Rust's installer puts it."""
    found = shutil.which("cargo")
    if found is None:
        usual = os.path.join(os.environ.get("CARGO_HOME") or os.path.join(os.path.expanduser("~"), ".cargo"), "bin")
        found = shutil.which("cargo", path=usual)
    if found is None:
        raise unittest.SkipTest("cargo is not on the PATH and not where Rust's installer puts it")
    return found


def tree(folder, but=()):
    """Every file under the folder: {its path from the folder, with forward slashes: its bytes}."""
    out = {}
    for at, _, names in os.walk(folder):
        for name in names:
            whole = os.path.join(at, name)
            path = os.path.relpath(whole, folder).replace(os.sep, "/")
            if not any(path == b or path.startswith(b + "/") for b in but):
                with open(whole, "rb") as f:
                    out[path] = f.read()
    return out


# What the spec says the folder holds, at its top, in the plugin's folder and in the Gate's folder, and nothing else.
AT_THE_TOP = ["README.md", "CLAUDE.md", "LICENSE", "build.ps1", ".claude-plugin", "plugin", "bin", "playbooks", "workbooks", "tools",
              "defaults.template.json", "map", "gate"]
IN_THE_GATES_FOLDER = ["Cargo.toml", "Cargo.lock", "build.rs", "src", "web", "tests", "README.md"]
HELPER_PROGRAMS = ["cope-relay.rs", "standin-host.rs", "standin-program.rs"]
PLAYBOOKS = ["runner", "charting", "grilling", "test"]
# What the folder must not hold, by the name of a file or a folder, wherever it would be.
NOWHERE = ["target", ".cope", ".beads", ".beads.gate.lock", ".git", "forms.txt", ".mcp.json"]
NOT_AT_THE_TOP = ["research", "reviews", "spike", "wayfinder"]
# The places of the repository that ship whole, and the two files in them that never ship.
WHOLE = ["README.md", "CLAUDE.md", "LICENSE", "build.ps1", ".claude-plugin", "plugin", "playbooks", "workbooks", "tools",
         "defaults.template.json", "map", "gate/Cargo.toml", "gate/Cargo.lock", "gate/build.rs", "gate/src", "gate/web",
         "gate/tests", "gate/README.md"]
NEVER = ["plugin/.mcp.json", "tools/pack/forms.txt"]
# The pieces of the folder the install program looks for, and what it needs on the machine, by the names its report
# gives them.
PIECES = ["gate", "defaults_template", "playbook", "workbooks", "the cards are OKF", "write the indexes"]
NEEDS = ["Claude Code", "git", "Beads", "Python", "Node", "the YAML library for Python"]
CRATES_REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def same(a, b):
    return os.path.normcase(os.path.realpath(a)) == os.path.normcase(os.path.realpath(b))


class TheZipFromTheRealRepository(unittest.TestCase):
    """The pack step is run once, for all the tests, and its zip unpacked once."""

    @classmethod
    def setUpClass(cls):
        cls.cargo = cargo()
        cls.top = tempfile.mkdtemp(prefix="pack-release-")
        cls.addClassCleanup(remove_for_real, cls.top)
        cls.out = os.path.join(cls.top, "out folder")
        # The build's programs are found by the folder cargo is in, whatever the PATH of this run holds. Nothing
        # of this run's environment may move the build of the unpacked folder out of that folder.
        cls.build_env = {name: value for name, value in os.environ.items()
                         if name.upper() not in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR")}
        cls.build_env["PATH"] = os.path.dirname(cls.cargo) + os.pathsep + os.environ.get("PATH", "")
        began = time.time()
        cls.done = subprocess.run([sys.executable, "-B", PACK, "--out", cls.out, "--cargo", cls.cargo],
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=cls.build_env)
        cls.took = time.time() - began
        cls.printed = cls.done.stdout.decode("utf-8", "replace").splitlines()
        cls.zip = os.path.join(cls.out, "COPE.zip")
        cls.unpacked = os.path.join(cls.top, "un packed folder")
        cls.folder = os.path.join(cls.unpacked, "COPE")
        if cls.done.returncode == 0:
            with zipfile.ZipFile(cls.zip) as z:
                z.extractall(cls.unpacked)
            print(f"the pack step took {cls.took:.0f} seconds; the zip is {os.path.getsize(cls.zip)} bytes",
                  file=sys.stderr)

    def setUp(self):
        if self.done.returncode != 0 and not self._testMethodName.startswith("test_the_pack_step_ends_with_0"):
            self.skipTest("the pack step made no zip")

    def at(self, path):
        return os.path.join(self.folder, *path.split("/"))

    def held_by_git(self):
        """The files git holds at the places that ship whole, less the two that never ship."""
        done = subprocess.run(["git", "-C", REPOSITORY, "ls-files", "-z", "--", *WHOLE], stdout=subprocess.PIPE,
                              env=dict(os.environ, GIT_LITERAL_PATHSPECS="1"))
        self.assertEqual(done.returncode, 0)
        return sorted(p for p in done.stdout.decode("utf-8").split("\0") if p and p not in NEVER)

    def made_up_machine(self, name):
        """A made-up home folder with a space in its name and a made-up PATH that holds no program; gives the home
        and the environment that names them, as the Gate's own tests name theirs."""
        machine = os.path.join(self.top, name)
        home, path, temp = (os.path.join(machine, part) for part in ("made up home", "made up path", "made up temp"))
        for folder in (home, path, temp):
            os.makedirs(folder)
        env = dict(os.environ, USERPROFILE=home, HOME=home, PATH=path, TEMP=temp, TMP=temp,
                   APPDATA=os.path.join(home, "AppData", "Roaming"), LOCALAPPDATA=os.path.join(home, "AppData", "Local"))
        return home, env

    def version_of(self, gate, name):
        _, env = self.made_up_machine(name)
        done = subprocess.run([gate, "version"], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env, timeout=60)
        self.assertEqual(done.returncode, 0, done.stderr.decode("utf-8", "replace"))
        return done.stdout.decode("utf-8").splitlines()

    # ---- the pack step, and its search ----

    def test_the_pack_step_ends_with_0_so_no_file_that_ships_and_not_the_gate_it_built_holds_a_form(self):
        said = "\n".join(self.printed) + "\n" + self.done.stderr.decode("utf-8", "replace")[-3000:]
        self.assertEqual(self.done.returncode, 0, said)
        self.assertEqual(self.printed, [os.path.join(self.out, "COPE"), self.zip])
        self.assertTrue(zipfile.is_zipfile(self.zip))

    def test_the_gate_in_the_zip_is_the_one_the_pack_step_built_for_64_bit_windows(self):
        with open(self.at(GATE), "rb") as f:
            gate = f.read()
        with open(os.path.join(REPOSITORY, ".cope", "target-pack", "release", "cope-gate.exe"), "rb") as f:
            self.assertEqual(gate, f.read())
        self.assertEqual(gate[:2], b"MZ")
        header = int.from_bytes(gate[0x3c:0x40], "little")
        self.assertEqual(gate[header:header + 4], b"PE\0\0")
        self.assertEqual(gate[header + 4:header + 6], b"\x64\x86")  # the machine it is for: x86-64

    def test_the_search_finds_no_form_in_the_unpacked_gate(self):
        done = subprocess.run([sys.executable, "-B", PACK, "--search-only", "--gate", self.at(GATE)],
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.assertEqual((done.returncode, done.stdout), (0, b""))

    # ---- what the zip holds ----

    def test_the_zip_unpacked_has_one_top_folder(self):
        self.assertEqual(os.listdir(self.unpacked), ["COPE"])
        self.assertTrue(os.path.isdir(self.folder))
        with zipfile.ZipFile(self.zip) as z:
            self.assertEqual({name.split("/")[0] for name in z.namelist()}, {"COPE"})

    def test_the_top_folder_holds_exactly_what_the_spec_lists(self):
        self.assertEqual(sorted(os.listdir(self.folder)), sorted(AT_THE_TOP))
        for name in ("README.md", "CLAUDE.md", "defaults.template.json"):
            self.assertTrue(os.path.isfile(self.at(name)), name)
        for name in ("map", "workbooks", "tools"):
            self.assertTrue(os.path.isdir(self.at(name)) and os.listdir(self.at(name)), name)

    def test_the_marketplace_file_names_one_plugin_cope_at_the_plugins_folder(self):
        self.assertEqual(os.listdir(self.at(".claude-plugin")), ["marketplace.json"])
        with open(self.at(".claude-plugin/marketplace.json"), encoding="utf-8") as f:
            self.assertEqual(json.load(f)["plugins"], [{"name": "cope", "source": "./plugin"}])

    def test_the_plugin_holds_its_manifest_and_the_commands_text_and_no_server_file(self):
        self.assertEqual(sorted(os.listdir(self.at("plugin"))), [".claude-plugin", "commands"])
        self.assertEqual(os.listdir(self.at("plugin/.claude-plugin")), ["plugin.json"])
        self.assertEqual(os.listdir(self.at("plugin/commands")), ["cope.md"])
        with open(self.at("plugin/.claude-plugin/plugin.json"), encoding="utf-8") as f:
            self.assertEqual(json.load(f)["name"], "cope")
        self.assertFalse(os.path.lexists(self.at("plugin/.mcp.json")))

    def test_the_gate_is_at_bin_and_nothing_else_is_there(self):
        self.assertEqual(os.listdir(self.at("bin")), ["cope-gate.exe"])
        self.assertTrue(os.path.isfile(self.at(GATE)))

    def test_playbooks_holds_the_runner_charting_grilling_and_test_playbooks(self):
        self.assertEqual(sorted(os.listdir(self.at("playbooks"))), sorted(PLAYBOOKS))
        for name in PLAYBOOKS:
            self.assertTrue(os.path.isdir(self.at("playbooks/" + name)) and os.listdir(self.at("playbooks/" + name)), name)

    def test_tools_holds_the_tools_and_not_the_forms_list(self):
        for tool in ("okf/check.py", "okf/index.mjs", "install/install.json", "pack/pack.py"):
            self.assertTrue(os.path.isfile(self.at("tools/" + tool)), tool)
        self.assertFalse(os.path.lexists(self.at("tools/pack/forms.txt")))

    def test_the_gates_folder_holds_what_builds_the_gate_again_and_nothing_else(self):
        self.assertEqual(sorted(os.listdir(self.at("gate"))), sorted(IN_THE_GATES_FOLDER))
        for name in ("Cargo.toml", "Cargo.lock", "build.rs", "README.md", "src/main.rs", "src/lib.rs"):
            self.assertTrue(os.path.isfile(self.at("gate/" + name)), name)
        self.assertEqual(sorted(os.listdir(self.at("gate/src/bin"))), HELPER_PROGRAMS)
        for name in ("web", "tests"):
            self.assertTrue(os.listdir(self.at("gate/" + name)), name)

    def test_the_folder_holds_none_of_what_does_not_ship(self):
        for name in NOT_AT_THE_TOP + NOWHERE:
            self.assertFalse(os.path.lexists(self.at(name)), name)
        for at, folders, files in os.walk(self.folder):
            for name in folders + files:
                self.assertNotIn(name.lower(), NOWHERE, os.path.join(at, name))

    def test_every_file_but_the_gate_is_byte_for_byte_the_repositorys(self):
        unpacked = tree(self.folder)
        self.assertEqual(sorted(unpacked), sorted(self.held_by_git() + [GATE]))  # each file git holds there, no other
        del unpacked[GATE]
        self.assertGreater(len(unpacked), 100)
        for path, data in unpacked.items():
            with open(os.path.join(REPOSITORY, *path.split("/")), "rb") as f:
                self.assertEqual(data, f.read(), path)

    def test_the_lock_file_names_24_packages_and_every_one_but_the_gates_own_is_from_the_public_registry(self):
        with open(self.at("gate/Cargo.lock"), encoding="utf-8") as f:
            packages = [block.split("\n") for block in f.read().replace("\r\n", "\n").split("[[package]]\n")[1:]]
        self.assertEqual(len(packages), 24)
        sources = {}
        for lines in packages:
            name, = [line[len('name = "'):-1] for line in lines if line.startswith('name = "')]
            sources[name] = [line[len('source = "'):-1] for line in lines if line.startswith('source = "')]
        self.assertEqual(len(sources), 24)
        self.assertEqual(sources.pop("cope-gate"), [])
        self.assertEqual(len(sources), 23)
        for name, source in sources.items():
            self.assertEqual(source, [CRATES_REGISTRY], name)

    # ---- the unpacked Gate, started only as 'version' and as 'install --look', on a made-up machine ----

    def test_the_unpacked_gates_version_prints_a_version_line(self):
        printed = self.version_of(self.at(GATE), "machine for the version")
        self.assertEqual(len(printed), 1)
        self.assertTrue(VERSION_LINE.fullmatch(printed[0]), printed[0])

    def test_the_unpacked_gates_look_with_a_made_up_home_reports_every_piece_of_the_folder_there(self):
        home, env = self.made_up_machine("machine for the look")
        folder_before = tree(self.folder)
        done = subprocess.run([self.at(GATE), "install", "--look"], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              env=env, cwd=home, timeout=120)
        self.assertEqual(done.returncode, 0, done.stderr.decode("utf-8", "replace"))
        report = json.loads(done.stdout.decode("utf-8"))
        self.assertEqual(report["run"], "look")
        self.assertTrue(same(report["folder"], self.folder), report["folder"])
        self.assertTrue(same(report["home"], home), report["home"])
        self.assertEqual([piece["name"] for piece in report["pieces"]], PIECES)
        for piece in report["pieces"]:
            with self.subTest(piece=piece["name"]):
                self.assertEqual(piece["state"], "found")
                self.assertTrue(os.path.exists(piece["path"]), piece["path"])
                inside = os.path.relpath(os.path.realpath(piece["path"]), os.path.realpath(self.folder))
                self.assertFalse(inside.startswith("..") or os.path.isabs(inside), piece["path"])
        places = {piece["name"]: os.path.relpath(os.path.realpath(piece["path"]), os.path.realpath(self.folder))
                  .replace(os.sep, "/") for piece in report["pieces"]}
        self.assertEqual(places, {"gate": "bin/cope-gate.exe", "defaults_template": "defaults.template.json",
                                  "playbook": "playbooks/runner", "workbooks": "workbooks",
                                  "the cards are OKF": "tools/okf/check.py", "write the indexes": "tools/okf/index.mjs"})
        # The made-up PATH holds no program: so each of the six is missing, no piece is, and no program was run.
        self.assertEqual([(need["name"], need["state"]) for need in report["programs"]],
                         [(name, "missing") for name in NEEDS])
        self.assertEqual(report["missing"], NEEDS)
        # A look writes nothing: not in the made-up home, and not in the folder.
        self.assertEqual(tree(home), {})
        self.assertEqual(os.listdir(home), [])
        self.assertEqual(tree(self.folder), folder_before)

    # ---- the Gate built again, in the unpacked folder ----

    def test_cargo_build_release_in_the_unpacked_gates_folder_ends_with_0_and_makes_a_gate_that_prints_a_version_line(self):
        again = os.path.join(self.top, "un packed again")  # a folder of its own, so the first stays as it was unpacked
        with zipfile.ZipFile(self.zip) as z:
            z.extractall(again)
        gates_folder = os.path.join(again, "COPE", "gate")
        self.assertFalse(os.path.exists(os.path.join(gates_folder, "target")))
        began = time.time()
        done = subprocess.run([self.cargo, "build", "--release"], cwd=gates_folder, env=self.build_env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        print(f"the build in the unpacked folder took {time.time() - began:.0f} seconds", file=sys.stderr)
        self.assertEqual(done.returncode, 0, done.stdout.decode("utf-8", "replace")[-3000:])
        built = os.path.join(gates_folder, "target", "release", "cope-gate.exe")  # inside the unpacked folder
        self.assertTrue(os.path.isfile(built))
        printed = self.version_of(built, "machine for the rebuilt Gate")
        self.assertEqual(len(printed), 1)
        self.assertTrue(VERSION_LINE.fullmatch(printed[0]), printed[0])
        # It is a build of its own: its stamp is not the shipped Gate's.
        self.assertNotEqual(printed, self.version_of(self.at(GATE), "machine for the shipped Gate"))


class NothingIsLeftBehind(unittest.TestCase):
    def test_no_folder_of_this_test_is_left_in_the_temp_folder_and_nothing_is_made_at_the_top_of_the_repository(self):
        # Run after the class above, whose folder is removed when its last test ends.
        left = [name for name in os.listdir(tempfile.gettempdir()) if name.startswith("pack-release-")]
        self.assertEqual(left, [])
        for name in ("bin", "cope-gate.exe", "COPE", "COPE.zip"):
            self.assertFalse(os.path.lexists(os.path.join(REPOSITORY, name)), name)


def load_tests(loader, tests, pattern):
    """In the order they are written: the zip's tests, and then that nothing is left."""
    suite = unittest.TestSuite()
    for case in (TheZipFromTheRealRepository, NothingIsLeftBehind):
        suite.addTests(loader.loadTestsFromTestCase(case))
    return suite


if __name__ == "__main__":
    unittest.main()
