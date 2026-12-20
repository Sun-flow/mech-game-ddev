#!/usr/bin/env python3
"""Compare the golden digests of this branch with those of its base (SPECS.md 13.8, A144).

    python3 context/golden_digests.py
        builds the harness of the merge base with the default branch and of
        HEAD, runs every scenario with each, and compares (a few minutes)
    python3 context/golden_digests.py --print OUT [--no-build]
        writes this build's digests to OUT (CI: --no-build, after its build step)
    python3 context/golden_digests.py --base-build REV OUT
        builds REV's harness in a worktree and writes its digests to OUT
    python3 context/golden_digests.py --compare BASE_FILE HEAD_FILE --base REV
        compares two digest files; a difference passes only when the
        changes from REV to HEAD say the simulation changes

The digests are not committed: the default branch's are worked out from its
code. They may differ only when the branch says it changes the simulation:
`Sim: yes` in its work file (context/work/) or `sim` in the Compatibility
line of a log entry it adds (context/log/README.md). A scenario the base does
not list is new, and its lines are not compared. Exit status 1 on a
difference that is not declared, 2 on arguments it does not understand.
Needs Python 3, git and cargo only.
"""
import difflib
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = ".exe" if os.name == "nt" else ""


def run(args, cwd=ROOT, env=None):
    return subprocess.run(args, check=True, stdout=subprocess.PIPE, cwd=cwd, env=env).stdout.decode("utf-8")


def target_dir():
    return os.environ.get("CARGO_TARGET_DIR") or os.path.join(ROOT, "target")


def build(source):
    """Builds the harness of the checkout at `source` into the shared target folder."""
    env = dict(os.environ, CARGO_TARGET_DIR=target_dir())
    subprocess.run(["cargo", "build", "-p", "harness", "--locked"], check=True, cwd=source, env=env)
    return os.path.join(target_dir(), "debug", "mech-harness" + EXE)


def produce(harness):
    lines = []
    for name in run([harness, "scenario", "--list"]).split():
        lines += run([harness, "scenario", name]).splitlines()
    return lines


def write(path, lines):
    folder = os.path.dirname(os.path.abspath(path))
    os.makedirs(folder, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(lines) + "\n")


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read().splitlines()


def base_digests(rev):
    """The digests of `rev`, built in a worktree beside the target folder."""
    tree = os.path.join(target_dir(), "golden-base")
    if os.path.exists(tree):
        subprocess.run(["git", "worktree", "remove", "--force", tree], cwd=ROOT, check=False)
        shutil.rmtree(tree, ignore_errors=True)
    subprocess.run(["git", "worktree", "add", "--detach", tree, rev], check=True, cwd=ROOT,
                   stdout=subprocess.DEVNULL)
    try:
        return produce(build(tree))
    finally:
        subprocess.run(["git", "worktree", "remove", "--force", tree], cwd=ROOT, check=False)


def declares_sim(base, head="HEAD"):
    """Whether the changes from `base` to `head` say the simulation changes."""
    changed = run(["git", "diff", "--name-only", "--diff-filter=AM", base, head]).split()
    for path in changed:
        if not path.endswith(".md"):
            continue
        if path.startswith("context/work/") and not path.endswith("README.md"):
            text = run(["git", "show", "%s:%s" % (head, path)])
            if re.search(r"^- Sim:\s*yes\b", text, re.MULTILINE | re.IGNORECASE):
                return True
        if path.startswith("context/log/") and not path.endswith("README.md"):
            text = run(["git", "show", "%s:%s" % (head, path)])
            match = re.search(r"^- Compatibility:(.*)$", text, re.MULTILINE)
            if match and re.search(r"\bsim\b", match.group(1)):
                return True
    return False


def scenario_of(line):
    """The scenario a digest or result line belongs to: its second word."""
    words = line.split(" ")
    return words[1] if len(words) > 1 else ""


def without_new_scenarios(old, new):
    """The lines of `new` whose scenario `old` lists, and the names of the others.

    A scenario the base does not list is new (SPECS.md 13.8): its lines are not compared.
    """
    known = {scenario_of(line) for line in old}
    kept = [line for line in new if scenario_of(line) in known]
    added = []
    for line in new:
        name = scenario_of(line)
        if name not in known and name not in added:
            added.append(name)
    return kept, added


def compare(old, new, base):
    new, added = without_new_scenarios(old, new)
    if added:
        print("New scenarios, not compared: %s" % ", ".join(added))
    if old == new:
        print("OK: the %d lines of the golden digests match the base's" % len(new))
        return 0
    diff = list(difflib.unified_diff(old, new, "base", "this build", lineterm="", n=0))
    changed = sum(1 for line in diff if line[:1] in "+-" and line[:3] not in ("+++", "---"))
    if declares_sim(base):
        print("OK: %d lines of the golden digests changed, and this branch says it "
              "changes the simulation" % changed)
        return 0
    print("\n".join(diff[:40]))
    print("FAIL: %d lines of the golden digests changed, but this branch does not say it "
          "changes the simulation. If it means to, write `- Sim: yes` in its work file, or "
          "`sim` in its log entry's Compatibility line; if not, the code is wrong." % changed)
    return 1


def default_base():
    remote = "origin/main"
    return run(["git", "merge-base", remote, "HEAD"]).strip()


def main(argv):
    if argv == []:
        base = default_base()
        old = base_digests(base)
        new = produce(build(ROOT))
        return compare(old, new, base)
    if len(argv) in (2, 3) and argv[0] == "--print" and argv[2:] in ([], ["--no-build"]):
        harness = (os.path.join(target_dir(), "debug", "mech-harness" + EXE)
                   if argv[2:] else build(ROOT))
        lines = produce(harness)
        write(argv[1], lines)
        print("Wrote %s: %d lines" % (argv[1], len(lines)))
        return 0
    if len(argv) == 3 and argv[0] == "--base-build":
        lines = base_digests(argv[1])
        write(argv[2], lines)
        print("Wrote %s: %d lines of %s" % (argv[2], len(lines), argv[1]))
        return 0
    if len(argv) == 5 and argv[0] == "--compare" and argv[3] == "--base":
        return compare(read(argv[1]), read(argv[2]), argv[4])
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
