# The pack step. It makes, from the repository, the one folder that ships and the zip of it:
#
#   python tools/pack/pack.py --out <folder> [--gate <file>] [--cargo <program> [<word> ...]]
#                                            [--repository <folder>] [--list <file>]
#
# It builds the Gate for release with cargo into a target folder of its own, '.cope/target-pack', or takes a ready
# one named with '--gate'. Then, before it makes anything, it searches every file that is to ship and that Gate, as
# below. On a find it ends with 1, prints what the search prints, and makes nothing. With none it makes, in the out
# folder, the folder 'COPE' and the zip 'COPE.zip', which holds that one top folder: a plain copy, byte for byte as
# it stands in the working copy, of every file git holds on the ship list (PLACES, less NEVER), and the Gate at the
# place 'tools/install/install.json' gives for the piece named 'gate'. It rewrites no file. It prints the folder and
# the zip, and ends with 0. It ends with 2, and makes nothing, where it cannot go on: git holds no file to ship at
# one of the places the folder must hold (MUST_HOLD; each such place is named), the build fails, the folder or the
# zip is there already, the Gate is empty or does not begin as a program for Windows does, a file git holds is not
# in the working copy, install.json gives no place, or the out folder is the repository or a folder in it that is
# not under its '.cope' folder.
# The build is told to shorten the paths of the machine it runs on, so that the built Gate holds none of them in the
# text of its failure messages: the pack step asks cargo ('cargo metadata') where each fetched crate's source is, and
# hands the build, in CARGO_ENCODED_RUSTFLAGS, one '--remap-path-prefix' for each folder those are kept in and one
# for the repository. Every such path is taken from the machine at the time; none is written into a file. Flags the
# environment already holds are kept, before these.
# '--cargo' names a program to run in cargo's place, with any words that go before 'build'; no such word may begin
# with '-'. The tests name a stand-in with it, so that none of them builds a Gate.
#
# Its other mode is the search alone:
#
#   python tools/pack/pack.py --search-only [--gate <file>] [--with-new-files] [--only <place> ...]
#                                           [--repository <folder>] [--list <file>]
#
# It searches every file of the repository that is to ship, and a built Gate where one is named, for the forms on one
# list: the author's first name, the name of the author's Windows account, the author's own folders, and any other
# folder or email address the list gives. It ends with 0 when it finds none. On a find it ends with 1 and prints one
# line for each line that holds a form, 'file:line: form, form', and for the built Gate 'file: form: N times'.
# The name of each file to ship, with its folders, is searched as a line of text is: 'file: in its name: form, form'.
# A file that is not text (it is not UTF-8, or it holds a NUL) is searched as the built Gate is, as bytes.
# It ends with 2 where it could not search at all.
#
# The list is 'forms.txt' beside this file. It is the only file the search does not read, and it never ships.
# Each line of it is 'kind: form'; a line that is empty or begins with '#' is passed over. The kinds:
#   first-name        whole word, letter case not counted
#   licensor-surname  not searched for: the first name passes where one plain space and then this word follow it
#   account           anywhere, also inside a longer word
#   folder            whole word
#   other-folder      whole word
#   email             anywhere
# A word is letters and digits: a form counts as a whole word where no letter or digit stands on either side of it.
#
# Python: the standard library only.
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))

# The files that are to ship are the files git holds at or under these places.
PLACES = [
    "README.md", "CLAUDE.md", "LICENSE", "build.ps1", ".claude-plugin", "plugin", "playbooks", "workbooks", "tools",
    "defaults.template.json", "map",
    "gate/Cargo.toml", "gate/Cargo.lock", "gate/build.rs", "gate/src", "gate/web", "gate/tests", "gate/README.md",
]
# What the folder that ships must hold to be whole: each of these places must yield a file, or nothing is made.
MUST_HOLD = PLACES + [
    ".claude-plugin/marketplace.json", "plugin/.claude-plugin/plugin.json", "plugin/commands/cope.md",
    "playbooks/runner", "playbooks/charting", "playbooks/grilling",
]
# Never searched and never shipped: the plugin's server file, which holds a path of the machine, and the list.
NEVER = ["plugin/.mcp.json", "tools/pack/forms.txt"]
# The file that gives the place of the Gate in the folder that ships.
INSTALL_LIST = "tools/install/install.json"
# The one top folder of what is made; the zip is this name with '.zip'.
TOP = "COPE"
# Where the pack step has the Gate built, from the top of the repository: a target folder of its own. Never the
# Gate's own 'gate/target' and never '.cope/target-main', which other work builds into.
BUILD_INTO = ".cope/target-pack"
# The Gate a release build makes, from the target folder.
BUILT = "release/cope-gate.exe"
# What stands between two flags in CARGO_ENCODED_RUSTFLAGS, so that a flag may hold a space.
FLAG_END = ""

WHOLE_WORD = {"first-name": True, "account": False, "folder": True, "other-folder": True, "email": False}
KINDS = list(WHOLE_WORD) + ["licensor-surname"]


class Stop(Exception):
    """The search could not be made."""


def read_list(path):
    """The list as [(kind, form)], in the order it is written."""
    try:
        with open(path, encoding="utf-8-sig") as f:
            lines = f.read().split("\n")
    except OSError as e:
        raise Stop(f"the list of forms cannot be read: {e}")
    forms = []
    for n, line in enumerate(lines, 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        kind, colon, form = line.partition(":")
        kind, form = kind.strip(), form.strip()
        if not colon or kind not in KINDS or not form:
            raise Stop(f"line {n} of the list of forms is not 'kind: form' with one of the kinds {', '.join(KINDS)}")
        forms.append((kind, form))
    return forms


def letters(form, encoding):
    """A pattern, as bytes, for the form in this encoding, with letter case not counted."""
    out = b""
    for letter in form:
        both = sorted({letter.lower().encode(encoding), letter.upper().encode(encoding), letter.encode(encoding)})
        out += b"(?:" + b"|".join(re.escape(b) for b in both) + b")"
    return out


def patterns(forms, encoding):
    """One compiled pattern for each form that is searched for: [(form, pattern)].

    With no encoding the patterns are for text. With one they are for bytes: 'utf-8' for one-byte letters and
    'utf-16-le' for two-byte letters."""
    surnames = [form for kind, form in forms if kind == "licensor-surname"]
    if encoding is None:
        word, space = r"[^\W_]", " "
        make = lambda form: re.escape(form)
        compile_ = lambda p: re.compile(p, re.IGNORECASE)
    else:
        nul = "\\x00" if encoding == "utf-16-le" else ""
        word, space = f"[A-Za-z0-9]{nul}", f" {nul}"
        make = lambda form: letters(form, encoding).decode("latin-1")
        compile_ = lambda p: re.compile(p.encode("latin-1"), re.DOTALL)
    out = []
    for kind, form in forms:
        if kind == "licensor-surname":
            continue
        p = make(form)
        if WHOLE_WORD[kind]:
            p = f"(?<!{word}){p}(?!{word})"
        if kind == "first-name":
            for surname in surnames:
                p += f"(?!{space}{make(surname)}(?!{word}))"  # one plain space, and nothing else, between them
        out.append((form, compile_(p)))
    return out


def files_to_ship(repository, with_new_files, only, the_list):
    """The files to search, as paths from the top of the repository with forward slashes, in order."""
    command = ["git", "-C", repository, "ls-files", "-z", "--cached"]
    if with_new_files:
        command += ["--others", "--exclude-standard"]
    command += ["--", *PLACES]
    try:
        done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              env=dict(os.environ, GIT_LITERAL_PATHSPECS="1"))
    except OSError as e:
        raise Stop(f"git cannot be run: {e}")
    if done.returncode != 0:
        raise Stop("git cannot list the files of " + repository + ": " + done.stderr.decode("utf-8", "replace").strip())
    listed = sorted(set(p for p in done.stdout.decode("utf-8", "surrogateescape").split("\0") if p))
    same = lambda a, b: os.path.normcase(os.path.realpath(a)) == os.path.normcase(os.path.realpath(b))
    never = [path.lower() for path in NEVER]  # letter case not counted: git may hold one under another case
    files = []
    for path in listed:
        if path.lower() in never or same(os.path.join(repository, path), the_list):
            continue
        if only is not None and not any(path == place or path.startswith(place + "/") for place in only):
            continue
        files.append(path)
    return files


def as_text(data):
    """The file's text, or None where it is not text. Data that holds a NUL is not text: it may be two-byte letters
    with no mark at its start, which the search of bytes knows and the search of text does not."""
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        try:
            return data.decode("utf-16")
        except UnicodeDecodeError:
            return None
    if b"\x00" in data:
        return None
    try:
        return data.decode("utf-8-sig")
    except UnicodeDecodeError:
        return None


def search_text(name, text, for_text):
    """One line to print for each line of the text that holds a form."""
    out = []
    for n, line in enumerate(text.split("\n"), 1):
        found = [form for form, pattern in for_text if pattern.search(line)]
        if found:
            out.append(f"{name}:{n}: {', '.join(found)}")
    return out


def search_bytes(name, data, for_one_byte, for_two_byte):
    """One line to print for each form the bytes hold, in one-byte or in two-byte letters, with how many times."""
    out = []
    for (form, one), (_, two) in zip(for_one_byte, for_two_byte):
        times = sum(1 for _ in one.finditer(data)) + sum(1 for _ in two.finditer(data))
        if times:
            out.append(f"{name}: {form}: {times} times")
    return out


def search(repository, the_list, gate, with_new_files, only):
    forms = read_list(the_list)
    for_text = patterns(forms, None)
    for_one_byte = patterns(forms, "utf-8")
    for_two_byte = patterns(forms, "utf-16-le")
    found = []
    for path in files_to_ship(repository, with_new_files, only, the_list):
        whole = os.path.join(repository, *path.split("/"))
        if not os.path.isfile(whole):
            continue  # git holds it and it is no longer there, or it is not a file
        in_name = [form for form, pattern in for_text if pattern.search(path)]
        if in_name:
            found.append(f"{path}: in its name: {', '.join(in_name)}")
        with open(whole, "rb") as f:
            data = f.read()
        text = as_text(data)
        if text is None:
            found += search_bytes(path, data, for_one_byte, for_two_byte)
        else:
            found += search_text(path, text, for_text)
    if gate is not None:
        try:
            with open(gate, "rb") as f:
                data = f.read()
        except OSError as e:
            raise Stop(f"the built Gate cannot be read: {e}")
        found += search_bytes(gate, data, for_one_byte, for_two_byte)
    return found


def gate_place(repository):
    """Where the Gate goes in the folder that ships: the place the repository's install.json gives for it."""
    path = os.path.join(repository, *INSTALL_LIST.split("/"))
    try:
        with open(path, encoding="utf-8-sig") as f:
            pieces = json.load(f)["pieces"]
        places = [piece["place"] for piece in pieces if piece["name"] == "gate"]
    except (OSError, ValueError, KeyError, TypeError) as e:
        raise Stop(f"{INSTALL_LIST} cannot be read for the Gate's place: {e}")
    if len(places) != 1 or not isinstance(places[0], str):
        raise Stop(f"{INSTALL_LIST} does not give one place for the piece named 'gate'")
    parts = places[0].split("/")
    if not places[0] or "\\" in places[0] or ":" in places[0] or any(part in ("", ".", "..") for part in parts):
        raise Stop(f"{INSTALL_LIST} gives the Gate a place that is not a plain path inside the folder: {places[0]}")
    return places[0]


def shortened(repository, cargo, manifest):
    """The flags that tell the compiler to shorten the paths of this machine in what it builds: one for each folder
    cargo keeps the source of fetched crates in, as cargo itself gives them, and one for the repository."""
    try:
        done = subprocess.run([*cargo, "metadata", "--format-version", "1", "--manifest-path", manifest],
                              stdout=subprocess.PIPE)
    except OSError as e:
        raise Stop(f"the build cannot be run ({cargo[0]}): {e}")
    if done.returncode != 0:
        raise Stop(f"cargo could not say where the crates are: 'metadata' ended with code {done.returncode}")
    try:
        packages = json.loads(done.stdout.decode("utf-8"))["packages"]
        # A package with a source was fetched: its folder is one of many in the folder cargo keeps such sources in.
        kept_in = [os.path.dirname(os.path.dirname(p["manifest_path"])) for p in packages if p["source"] is not None]
    except (ValueError, KeyError, TypeError) as e:
        raise Stop(f"cargo could not say where the crates are: what 'metadata' printed cannot be read: {e!r}")
    flags = []
    for folder, said in [(folder, "crates") for folder in kept_in] + [(os.path.abspath(repository), TOP)]:
        flag = f"--remap-path-prefix={folder}={said}"
        if folder and flag not in flags:
            flags.append(flag)
    return flags


def with_flags(flags):
    """The environment for the build: this one, with the flags after any it already hands the compiler."""
    env = dict(os.environ)
    encoded = [name for name in env if name.upper() == "CARGO_ENCODED_RUSTFLAGS"]
    plain = [name for name in env if name.upper() == "RUSTFLAGS"]
    if encoded:  # cargo reads this one before the plain one
        held = [flag for name in encoded for flag in env.pop(name).split(FLAG_END) if flag]
    else:
        held = [flag for name in plain for flag in env.pop(name).split(" ") if flag]
    env["CARGO_ENCODED_RUSTFLAGS"] = FLAG_END.join(held + flags)
    return env


def build(repository, cargo):
    """Builds the Gate for release into a target folder of the pack step's own; gives the built Gate's file."""
    target = os.path.join(repository, *BUILD_INTO.split("/"))
    built = os.path.join(target, *BUILT.split("/"))
    manifest = os.path.join(repository, "gate", "Cargo.toml")
    command = [*cargo, "build", "--release", "--manifest-path", manifest, "--target-dir", target]
    env = with_flags(shortened(repository, cargo, manifest))
    if os.path.isfile(built):
        os.remove(built)  # so that a Gate of an earlier build is never taken for this one's
    try:
        # What the build prints is not what the pack step prints.
        done = subprocess.run(command, stdout=sys.stderr, env=env)
    except OSError as e:
        raise Stop(f"the build cannot be run ({cargo[0]}): {e}")
    if done.returncode != 0:
        raise Stop(f"the build of the Gate ended with code {done.returncode}")
    if not os.path.isfile(built):
        raise Stop(f"the build ended with code 0 and made no Gate at {built}")
    return built


def a_program(gate):
    """Stops where the Gate is not a program for Windows: it is empty, or its first two bytes are not 'MZ'."""
    try:
        with open(gate, "rb") as f:
            start = f.read(2)
    except OSError as e:
        raise Stop(f"the built Gate cannot be read: {e}")
    if start != b"MZ":
        why = "it is empty" if not start else "it does not begin with the two bytes 'MZ'"
        raise Stop(f"{gate} is not a program for Windows: {why}. Nothing is made")


def inside(folder, of):
    """Whether the folder is the other folder or is in it, whatever way either is written."""
    folder, of = (os.path.normcase(os.path.realpath(f)) for f in (folder, of))
    try:
        return os.path.commonpath([folder, of]) == of
    except ValueError:  # on two drives
        return False


def made(out):
    """The folder and the zip the pack step makes in the out folder."""
    folder = os.path.join(out, TOP)
    return folder, folder + ".zip"


def make(out, files, repository, gate, gate_at):
    """Makes the folder and the zip of it in the out folder. Every file is a plain copy: none is rewritten."""
    folder, packed = made(out)
    out_was_there = os.path.isdir(out)
    try:
        os.makedirs(out, exist_ok=True)
        os.mkdir(folder)
        for path, source in [(path, os.path.join(repository, *path.split("/"))) for path in files] + [(gate_at, gate)]:
            to = os.path.join(folder, *path.split("/"))
            os.makedirs(os.path.dirname(to), exist_ok=True)
            shutil.copyfile(source, to)
        with zipfile.ZipFile(packed, "w", zipfile.ZIP_DEFLATED) as z:
            for path in files + [gate_at]:
                z.write(os.path.join(folder, *path.split("/")), TOP + "/" + path)
    except OSError as e:
        # Neither was there before this run, so what there is of them is this run's: no half of them is left behind.
        shutil.rmtree(folder, ignore_errors=True)
        if os.path.lexists(packed):
            os.remove(packed)
        if not out_was_there and os.path.isdir(out) and not os.listdir(out):
            os.rmdir(out)
        raise Stop(f"the folder and the zip could not be made, and nothing of them is left: {e}")
    return folder, packed


def pack(repository, the_list, gate, out, cargo):
    """The pack step. Gives what to print and the code to end with."""
    if inside(out, repository) and not inside(out, os.path.join(repository, ".cope")):
        raise Stop(f"the out folder {out} is the repository or is in it: name a folder outside the repository, or "
                   "one under its '.cope' folder, which git ignores. Nothing is made")
    files = files_to_ship(repository, False, None, the_list)
    empty = [place for place in MUST_HOLD if not any(path == place or path.startswith(place + "/") for path in files)]
    for place in empty:
        print(f"pack.py: nothing to ship is at {place}", file=sys.stderr)
    if empty:
        raise Stop(f"git holds no file to ship at {len(empty)} of the places the folder must hold, so nothing is made")
    gate_at = gate_place(repository)
    for there in made(out):
        if os.path.lexists(there):
            raise Stop(f"{there} is there already: the pack step writes over nothing. Take it away and run again")
    for path in files:
        if not os.path.isfile(os.path.join(repository, *path.split("/"))):
            raise Stop(f"git holds {path} and it is not in the working copy, so what ships would lack it")
    if gate_at.lower() in (path.lower() for path in files):
        raise Stop(f"{INSTALL_LIST} gives the Gate the place of a file that ships: {gate_at}")
    if gate is None:
        gate = build(repository, cargo)
    a_program(gate)
    found = search(repository, the_list, gate, False, None)  # before anything is made
    if found:
        print(f"pack.py: {len(found)} finds. Nothing that holds a form may ship: no zip and no folder is made.",
              file=sys.stderr)
        return found, 1
    folder, packed = make(out, files, repository, gate, gate_at)
    return [folder, packed], 0


def place(text):
    text = text.replace("\\", "/")
    while text.startswith("./"):
        text = text[2:]
    return text.rstrip("/")


def main():
    parser = argparse.ArgumentParser(description="The pack step: the folder that ships and the zip of it, or the search alone.")
    parser.add_argument("--search-only", action="store_true", help="search, and make nothing")
    parser.add_argument("--out", metavar="<folder>", help="make the folder and the zip of it in this folder")
    parser.add_argument("--gate", metavar="<file>",
                        help="a built Gate: with --search-only it is searched as well, as bytes; with --out it is "
                             "the Gate that ships, and none is built")
    parser.add_argument("--cargo", metavar="<word>", nargs="+", default=["cargo"],
                        help="with --out: the program to build the Gate with, and any words that go before 'build'")
    parser.add_argument("--with-new-files", action="store_true",
                        help="also read the files git does not hold yet and does not ignore")
    parser.add_argument("--only", metavar="<place>", nargs="+",
                        help="keep the search to the files to ship at or under these places")
    parser.add_argument("--repository", metavar="<folder>", default=os.path.dirname(os.path.dirname(HERE)))
    parser.add_argument("--list", metavar="<file>", default=os.path.join(HERE, "forms.txt"))
    args = parser.parse_args()
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    if args.search_only == (args.out is not None):
        print("pack.py: give one of --search-only and --out <folder>", file=sys.stderr)
        return 2
    only = None if args.only is None else [place(p) for p in args.only]
    try:
        if args.out is not None:
            if only is not None or args.with_new_files:
                raise Stop("with --out, every file git holds on the ship list is packed and no other: "
                           "--only and --with-new-files go with --search-only")
            printed, code = pack(args.repository, args.list, args.gate, args.out, args.cargo)
            for line in printed:
                print(line)
            return code
        found = search(args.repository, args.list, args.gate, args.with_new_files, only)
    except Stop as e:
        print(f"pack.py: {e}", file=sys.stderr)
        return 2
    for line in found:
        print(line)
    if found:
        print(f"pack.py: {len(found)} finds. Nothing that holds a form may ship.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
