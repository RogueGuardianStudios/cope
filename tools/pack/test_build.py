# Tests of the build step, 'build.ps1' at the top of the folder.
#
# The build step is never run in the repository this file is in: it would leave a Gate in its 'bin' folder. Every
# test copies the script into a made-up folder, whose name holds a space, in the system's temp folder, and runs it
# there with a made-up PATH that holds one program: a stand-in for cargo. The stand-in keeps a record of what it was
# called with, writes the bytes it was given as the built Gate where a release build would leave it, and ends with
# the code it was given. So no test builds a Gate or needs Rust.
#
# The build step asks the Gate it put in place for its version, so the stand-in has to hand over a program that runs.
# It is a Gate already built on this machine, wherever one is; where none is, the tests that need one are skipped.
#
#   python -B tools/pack/test_build.py
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TOP = os.path.dirname(os.path.dirname(HERE))
SCRIPT = os.path.join(TOP, "build.ps1")
# The one command, as the README and the note for Claude give it.
COMMAND = r"powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1"

STAND_IN_CARGO = r'''
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
with open(os.path.join(here, "calls.json"), "a", encoding="utf-8") as f:
    f.write(json.dumps(args) + "\n")
print("stand-in cargo: Compiling")
built = os.path.join(here, "built.bin")
if os.path.isfile(built):
    target = args[args.index("--target-dir") + 1]
    for name in ("cope-gate.exe", "cope-relay.exe", "standin-host.exe", "standin-program.exe"):
        to = os.path.join(target, "release", name)
        os.makedirs(os.path.dirname(to), exist_ok=True)
        shutil = __import__("shutil")
        shutil.copyfile(built, to)
with open(os.path.join(here, "code.txt")) as f:
    sys.exit(int(f.read()))
'''


def a_built_gate():
    """A Gate already built on this machine, or None."""
    for at in ("gate/target/release", "gate/target/debug", ".cope/target-main/debug", ".cope/target-main/release",
               ".cope/target-pack/release", "bin"):
        gate = os.path.join(TOP, *at.split("/"), "cope-gate.exe")
        if os.path.isfile(gate):
            return gate
    return None


def tree(folder):
    out = {}
    for at, _, names in os.walk(folder):
        for name in names:
            whole = os.path.join(at, name)
            with open(whole, "rb") as f:
                out[os.path.relpath(whole, folder).replace(os.sep, "/")] = f.read()
    return out


def gate_place():
    with open(os.path.join(TOP, "tools", "install", "install.json"), encoding="utf-8-sig") as f:
        return [piece["place"] for piece in json.load(f)["pieces"] if piece["name"] == "gate"][0]


class BuildStep(unittest.TestCase):
    def setUp(self):
        self.powershell = shutil.which("powershell")
        if self.powershell is None:
            self.skipTest("Windows PowerShell is not on the PATH")
        self.top = tempfile.mkdtemp(prefix="build-test-")
        self.addCleanup(shutil.rmtree, self.top, True)
        self.clone = os.path.join(self.top, "a made up clone")
        os.makedirs(os.path.join(self.clone, "gate"))
        shutil.copyfile(SCRIPT, os.path.join(self.clone, "build.ps1"))
        with open(os.path.join(self.clone, "gate", "Cargo.toml"), "w") as f:
            f.write('[package]\nname = "made-up"\n')
        self.programs = os.path.join(self.top, "made up programs")
        os.mkdir(self.programs)
        with open(os.path.join(self.programs, "cargo.py"), "w", encoding="utf-8") as f:
            f.write(STAND_IN_CARGO)
        with open(os.path.join(self.programs, "cargo.cmd"), "w") as f:
            f.write(f'@"{sys.executable}" -B "%~dp0cargo.py" %*\r\n')
        self.cargo_ends_with(0)
        self.path = self.programs

    def cargo_ends_with(self, code):
        with open(os.path.join(self.programs, "code.txt"), "w") as f:
            f.write(str(code))

    def cargo_builds(self, gate):
        shutil.copyfile(gate, os.path.join(self.programs, "built.bin"))

    def a_gate(self):
        gate = a_built_gate()
        if gate is None:
            self.skipTest("no Gate is built on this machine for the stand-in to hand over")
        self.cargo_builds(gate)
        return gate

    def calls(self):
        at = os.path.join(self.programs, "calls.json")
        if not os.path.isfile(at):
            return []
        with open(at, encoding="utf-8") as f:
            return [json.loads(line) for line in f if line.strip()]

    def build(self, cwd=None):
        """Runs the one command; gives the ending code and what it printed."""
        env = {name: value for name, value in os.environ.items() if name.upper() not in ("PATH", "CARGO_TARGET_DIR")}
        env["PATH"] = self.path
        done = subprocess.run(
            [self.powershell, "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", os.path.join(cwd and self.clone or ".", "build.ps1")],
            cwd=cwd or self.clone, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        return done.returncode, done.stdout.decode("utf-8", "replace")

    def in_bin(self):
        at = os.path.join(self.clone, "bin")
        return sorted(os.listdir(at)) if os.path.isdir(at) else None


class WithCargoThere(BuildStep):
    def test_it_builds_for_release_from_the_gates_build_file_into_the_gates_own_target_folder(self):
        self.a_gate()
        code, said = self.build()
        self.assertEqual(code, 0, said)
        self.assertEqual(self.calls(), [["build", "--release", "--manifest-path", os.path.join(self.clone, "gate", "Cargo.toml"),
                                         "--target-dir", os.path.join(self.clone, "gate", "target")]])

    def test_the_gate_and_no_other_program_is_put_at_the_place_the_install_looks(self):
        gate = self.a_gate()
        code, said = self.build()
        self.assertEqual(code, 0, said)
        self.assertEqual(gate_place(), "bin/cope-gate.exe")
        self.assertEqual(self.in_bin(), ["cope-gate.exe"])
        with open(os.path.join(self.clone, *gate_place().split("/")), "rb") as f, open(gate, "rb") as g:
            self.assertEqual(f.read(), g.read())

    def test_it_prints_the_gates_version_line_and_what_to_do_next(self):
        gate = self.a_gate()
        version = subprocess.run([gate, "version"], stdout=subprocess.PIPE).stdout.decode().strip()
        code, said = self.build()
        self.assertEqual(code, 0, said)
        self.assertIn(f"The Gate is built: {version}", said)
        self.assertIn("Next: open this folder in Claude Code", said)

    def test_it_writes_nowhere_but_the_build_folder_and_bin(self):
        self.a_gate()
        before = tree(self.clone)
        code, said = self.build()
        self.assertEqual(code, 0, said)
        after = tree(self.clone)
        new = sorted(path for path in after if path not in before)
        self.assertEqual([path for path in new if not path.startswith(("gate/target/", "bin/"))], [])
        self.assertEqual({path: data for path, data in after.items() if path in before}, before)

    def test_run_twice_it_ends_the_same_and_replaces_the_gate_that_was_there(self):
        self.a_gate()
        self.assertEqual(self.build()[0], 0)
        with open(os.path.join(self.clone, "bin", "cope-gate.exe"), "wb") as f:
            f.write(b"an older Gate")
        code, said = self.build()
        self.assertEqual(code, 0, said)
        self.assertEqual(self.in_bin(), ["cope-gate.exe"])
        self.assertNotEqual(tree(self.clone)["bin/cope-gate.exe"], b"an older Gate")

    def test_it_works_from_whatever_folder_the_terminal_is_in(self):
        self.a_gate()
        code, said = self.build(cwd=self.top)
        self.assertEqual(code, 0, said)
        self.assertEqual(self.in_bin(), ["cope-gate.exe"])
        self.assertFalse(os.path.exists(os.path.join(self.top, "bin")))


class WhereItStops(BuildStep):
    def test_with_no_cargo_it_writes_nothing_says_rust_is_needed_and_ends_not_0(self):
        self.path = os.path.join(self.top, "an empty folder")
        os.mkdir(self.path)
        before = tree(self.clone)
        code, said = self.build()
        self.assertNotEqual(code, 0)
        self.assertIn("Rust is needed", said)
        self.assertIn("https://rustup.rs/", said)
        self.assertEqual(tree(self.clone), before)
        self.assertEqual(self.calls(), [])

    def test_where_the_build_fails_the_gate_in_bin_is_left_as_it_was(self):
        gate = a_built_gate()
        if gate is not None:
            self.cargo_builds(gate)  # a Gate is left by the failed build, and still it is not put in place
        self.cargo_ends_with(3)
        os.mkdir(os.path.join(self.clone, "bin"))
        with open(os.path.join(self.clone, "bin", "cope-gate.exe"), "wb") as f:
            f.write(b"the Gate that was there")
        code, said = self.build()
        self.assertNotEqual(code, 0)
        self.assertIn("ended with code 3", said)
        self.assertEqual(tree(self.clone)["bin/cope-gate.exe"], b"the Gate that was there")

    def test_where_the_build_fails_and_there_was_no_bin_none_is_made(self):
        self.cargo_ends_with(1)
        code, _ = self.build()
        self.assertNotEqual(code, 0)
        self.assertIsNone(self.in_bin())

    def test_a_build_that_ends_with_0_and_makes_no_gate_ends_not_0(self):
        code, said = self.build()
        self.assertNotEqual(code, 0)
        self.assertIn("made no Gate", said)
        self.assertIsNone(self.in_bin())


class TheScriptAndWhatNamesIt(unittest.TestCase):
    def read(self, name):
        with open(os.path.join(TOP, name), encoding="utf-8-sig") as f:
            return f.read().replace("\r\n", "\n")

    def test_the_script_is_plain_ascii_so_that_windows_powershell_reads_it_as_written(self):
        with open(SCRIPT, "rb") as f:
            data = f.read()
        self.assertTrue(all(byte < 128 for byte in data))

    def test_the_script_gives_its_own_command_as_the_readme_does(self):
        self.assertIn("#   " + COMMAND + "\n", self.read("build.ps1"))

    def test_the_readme_gives_the_command_whole_in_a_code_block(self):
        inside, lines = False, []
        for line in self.read("README.md").split("\n"):
            if line.strip().startswith("```"):
                inside = not inside
            elif inside:
                lines.append(line.strip())
        self.assertIn(COMMAND, lines)

    def test_the_note_for_claude_gives_the_command_word_for_word(self):
        self.assertIn(COMMAND, self.read("CLAUDE.md"))

    def test_the_repository_this_file_is_in_holds_no_built_gate_unless_it_is_the_public_clone(self):
        if not os.path.isfile(os.path.join(TOP, ".cope-public-clone")):
            self.assertFalse(os.path.lexists(os.path.join(TOP, "bin", "cope-gate.exe")),
                             "the build step was run in the repository COPE is made in")


if __name__ == "__main__":
    unittest.main()
