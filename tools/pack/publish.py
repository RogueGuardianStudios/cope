# The publish step. It makes, from the repository, the content of the public repo as one commit:
#
#   python tools/pack/publish.py --into <folder> [--repository <folder>] [--list <file>]
#
# The folder is outside the repository. It is not there yet, or is empty, or is a git repository with no commit and
# no file, such as a fresh clone of the empty public repo.
#
# It uses the pack step's own ship list and its own name search, from 'pack.py' beside this file. It searches first:
# every file that is to ship, and the two files it writes itself. On a find it ends with 1, prints what the search
# prints, and writes nothing. With none, the folder holds exactly: every file git holds on the ship list, a plain
# copy, byte for byte as it stands in the working copy; the public repo's own '.gitignore'; and the marker
# '.cope-public-clone', by which the note for Claude knows the public clone from the repository COPE is made in.
# It holds no built Gate. It then makes one commit with no parent, by this machine's git identity, with the message
# 'COPE <version>', and tags it 'v<version>'. The version is read from the Gate's build file, 'gate/Cargo.toml'.
# Line ends are committed as they stand: git is told to change none.
#
# It does not push, adds no remote, and changes no file of the repository it reads. It prints the folder, the
# commit and the tag, and ends with 0.
#
# It ends with 2, and writes nothing, where it cannot go on: the list of forms cannot be read, git holds no file to
# ship at one of the places the folder must hold, a file git holds is not in the working copy, this machine's git
# identity holds no name or no email, the folder is the repository or is in it, the folder holds a commit, or the
# folder holds any file of its own.
#
# Python: the standard library only.
import argparse
import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pack  # noqa: E402  the pack step: the ship list and the name search are its own

Stop = pack.Stop

# The public repo's own '.gitignore': what a person's build and install write into their clone. Each line begins
# with '/', so that it holds at the top of the clone alone: a plain 'bin/' would also leave out 'gate/src/bin',
# which ships.
IGNORE_NAME = ".gitignore"
IGNORE_TEXT = "/bin/\n/gate/target/\n/plugin/.mcp.json\n"
# The marker of the public clone. The repository COPE is made in never holds a file of this name.
MARKER_NAME = ".cope-public-clone"
MARKER_TEXT = "COPE {version}\nThis file marks the public clone of COPE. The note for Claude, CLAUDE.md, looks for it.\n"
# The file the version is read from.
BUILD_FILE = "gate/Cargo.toml"


def git(folder, *words, check=True, env=None):
    """Runs git in the folder; gives what it printed. Stops where it ends with a code that is not 0."""
    try:
        done = subprocess.run(["git", "-C", folder, *words], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    except OSError as e:
        raise Stop(f"git cannot be run: {e}")
    if check and done.returncode != 0:
        raise Stop(f"git {' '.join(words)} ended with code {done.returncode} in {folder}: "
                   + done.stderr.decode("utf-8", "replace").strip())
    return done.returncode, done.stdout.decode("utf-8", "replace").strip()


def version_of(repository):
    """The version in the Gate's build file: the first 'version = "..."' under '[package]'."""
    path = os.path.join(repository, *BUILD_FILE.split("/"))
    try:
        with open(path, encoding="utf-8-sig") as f:
            text = f.read()
    except OSError as e:
        raise Stop(f"{BUILD_FILE} cannot be read for the version: {e}")
    package = re.search(r"(?ms)^\[package\]\s*$(.*?)(?=^\[|\Z)", text)
    found = package and re.search(r'(?m)^version\s*=\s*"([^"\s]+)"\s*$', package.group(1))
    if not found:
        raise Stop(f"{BUILD_FILE} gives no version under [package]")
    return found.group(1)


def identity(repository):
    """This machine's git identity, as git gives it in the repository: the name and the email."""
    out = []
    for key in ("user.name", "user.email"):
        code, said = git(repository, "config", "--get", key, check=False)
        if code != 0 or not said:
            raise Stop(f"this machine's git identity holds no {key.split('.')[1]} ('git config {key}'): the commit "
                       "is made by that identity, and none is made up. Nothing is written")
        out.append(said)
    return out


def state_of(into, repository):
    """Stops where the folder cannot be published into; says whether it is a git repository already."""
    if pack.inside(into, repository):
        raise Stop(f"the folder {into} is the repository or is in it: name a folder outside the repository. "
                   "Nothing is written")
    if not os.path.lexists(into):
        return False
    if not os.path.isdir(into):
        raise Stop(f"{into} is there and is not a folder. Nothing is written")
    own = sorted(name for name in os.listdir(into) if name != ".git")
    if own:
        raise Stop(f"the folder {into} holds files of its own ({', '.join(own[:5])}{', ...' if len(own) > 5 else ''}): "
                   "the publish step writes over nothing. Nothing is written")
    if not os.path.lexists(os.path.join(into, ".git")):
        return False
    code, top = git(into, "rev-parse", "--show-toplevel", check=False)
    if code != 0 or not pack.inside(top, into) or not pack.inside(into, top):
        raise Stop(f"the folder {into} holds a '.git' and is not the top of a git repository. Nothing is written")
    code, _ = git(into, "rev-parse", "--verify", "--quiet", "HEAD", check=False)
    if code == 0:
        raise Stop(f"the folder {into} already holds a commit: the publish step makes the first commit and no other. "
                   "Nothing is written")
    code, tags = git(into, "tag", "--list")
    if tags:
        raise Stop(f"the folder {into} already holds a tag. Nothing is written")
    return True


def publish(repository, the_list, into):
    """The publish step. Gives what to print and the code to end with."""
    repository = os.path.abspath(repository)
    into = os.path.abspath(into)
    is_git = state_of(into, repository)
    files = pack.files_to_ship(repository, False, None, the_list)
    empty = [p for p in pack.MUST_HOLD if not any(path == p or path.startswith(p + "/") for path in files)]
    for place in empty:
        print(f"publish.py: nothing to ship is at {place}", file=sys.stderr)
    if empty:
        raise Stop(f"git holds no file to ship at {len(empty)} of the places the folder must hold, so nothing is written")
    for path in files:
        if not os.path.isfile(os.path.join(repository, *path.split("/"))):
            raise Stop(f"git holds {path} and it is not in the working copy, so what is published would lack it")
    version = version_of(repository)
    written = {IGNORE_NAME: IGNORE_TEXT, MARKER_NAME: MARKER_TEXT.format(version=version)}
    for name in written:
        if name.lower() in (path.lower() for path in files):
            raise Stop(f"{name} is on the ship list, and the publish step writes a file of that name. Nothing is written")
        if os.path.lexists(os.path.join(repository, name)) and name == MARKER_NAME:
            raise Stop(f"the repository holds a file named {MARKER_NAME}: it is the public clone's alone. Nothing is written")
    gate_at = pack.gate_place(repository)
    if gate_at.lower() in (path.lower() for path in files):
        raise Stop(f"{pack.INSTALL_LIST} gives the Gate the place of a file that ships: {gate_at}")
    name, email = identity(repository)

    # The search, before anything is written: the files to ship, and the two this step writes.
    found = pack.search(repository, the_list, None, False, None)
    for_text = pack.patterns(pack.read_list(the_list), None)
    for path, text in written.items():
        found += pack.search_text(path, text, for_text)
    if found:
        print(f"publish.py: {len(found)} finds. Nothing that holds a form may be published: nothing is written.",
              file=sys.stderr)
        return found, 1

    was_there = os.path.isdir(into)
    try:
        os.makedirs(into, exist_ok=True)
        if not is_git:
            git(into, "init", "-q", "-b", "main")
        for path in files:
            to = os.path.join(into, *path.split("/"))
            os.makedirs(os.path.dirname(to), exist_ok=True)
            shutil.copyfile(os.path.join(repository, *path.split("/")), to)
        for path, text in written.items():
            with open(os.path.join(into, path), "w", encoding="utf-8", newline="") as f:
                f.write(text)
        same = ["-c", "core.autocrlf=false", "-c", "core.safecrlf=false"]  # line ends are committed as they stand
        git(into, *same, "add", "-A")
        _, listed = git(into, "-c", "core.quotepath=false", "ls-files")
        held = sorted(listed.split("\n")) if listed else []
        wanted = sorted(files + list(written))
        if held != wanted:
            lacks = [p for p in wanted if p not in held][:5]
            more = [p for p in held if p not in wanted][:5]
            raise Stop("what git took up in the folder is not what was to be published. "
                       f"It lacks: {', '.join(lacks) or 'nothing'}. It holds besides: {', '.join(more) or 'nothing'}")
        by = ["-c", f"user.name={name}", "-c", f"user.email={email}", "-c", "commit.gpgsign=false",
              "-c", "tag.gpgsign=false"]
        git(into, *same, *by, "commit", "-q", "--no-verify", "-m", f"COPE {version}")
        _, commit = git(into, "rev-parse", "HEAD")
        git(into, *by, "tag", "-a", f"v{version}", "-m", f"COPE {version}", commit)
    except (OSError, Stop) as e:
        # What was written is this run's: none of it is left behind, and a folder that was a repository stays one.
        for entry in (os.listdir(into) if os.path.isdir(into) else []):
            if entry == ".git" and is_git:
                continue
            whole = os.path.join(into, entry)
            if os.path.isdir(whole) and not os.path.islink(whole):
                shutil.rmtree(whole, onerror=_writable_and_again)
            else:
                os.remove(whole)
        if is_git:
            # It holds no commit, no tag and nothing in its index again, as before this run.
            git(into, "tag", "-d", f"v{version}", check=False)
            git(into, "update-ref", "-d", "HEAD", check=False)
            git(into, "read-tree", "--empty", check=False)
        elif not was_there and os.path.isdir(into) and not os.listdir(into):
            os.rmdir(into)
        raise Stop(f"the folder could not be published into, and nothing of this run is left in it: {e}")
    return [into, f"commit {commit}  COPE {version}  by {name} <{email}>", f"tag v{version}",
            "Nothing was pushed."], 0


def _writable_and_again(function, path, _):
    """Git marks its own files read-only, and on Windows such a file is not removed until the mark is cleared."""
    import stat
    os.chmod(path, stat.S_IWRITE)
    function(path)


def main():
    parser = argparse.ArgumentParser(description="The publish step: the public repo's content, as one commit.")
    parser.add_argument("--into", metavar="<folder>", required=True, help="the folder to publish into")
    parser.add_argument("--repository", metavar="<folder>", default=os.path.dirname(os.path.dirname(HERE)))
    parser.add_argument("--list", metavar="<file>", default=os.path.join(HERE, "forms.txt"))
    args = parser.parse_args()
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    try:
        printed, code = publish(args.repository, args.list, args.into)
    except Stop as e:
        print(f"publish.py: {e}", file=sys.stderr)
        return 2
    for line in printed:
        print(line)
    return code


if __name__ == "__main__":
    sys.exit(main())
