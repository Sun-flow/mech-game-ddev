#!/usr/bin/env python3
"""List or delete cargo's build output in this checkout and its worktrees.

    python3 context/clean_builds.py            list each build folder and its size
    python3 context/clean_builds.py --delete   delete them

A build folder is a folder cargo writes and can write again: `debug`,
`release`, `doc`, `tmp`, `package` and `flycheck0` inside a `target` folder,
or inside $CARGO_TARGET_DIR when that is set. Everything else in `target`
(release zips, `dist`, git bundles, notes) is kept. Worktrees come from
`git worktree list`, so the main checkout and every worktree are covered.
Nothing is deleted while a game or harness built there is running, as Windows
keeps those files open (the delete of that folder fails and is reported).
Needs Python 3 and git only.
"""
import os
import shutil
import subprocess
import sys

BUILD_FOLDERS = ("debug", "release", "doc", "tmp", "package", "flycheck0")


def worktrees():
    out = subprocess.run(
        ["git", "worktree", "list", "--porcelain"],
        check=True,
        stdout=subprocess.PIPE,
    ).stdout.decode("utf-8")
    return [line[len("worktree "):] for line in out.splitlines() if line.startswith("worktree ")]


def size_of(path):
    total = 0
    for root, _, files in os.walk(path):
        for name in files:
            try:
                total += os.lstat(os.path.join(root, name)).st_size
            except OSError:
                pass
    return total


def targets():
    found = [os.path.join(tree, "target") for tree in worktrees()]
    if os.environ.get("CARGO_TARGET_DIR"):
        found.append(os.environ["CARGO_TARGET_DIR"])
    return [path for path in found if os.path.isdir(path)]


def main(argv):
    if argv not in ([], ["--delete"]):
        print(__doc__)
        return 2
    delete = argv == ["--delete"]
    total = 0
    failed = False
    for target in targets():
        for name in BUILD_FOLDERS:
            path = os.path.join(target, name)
            if not os.path.isdir(path):
                continue
            size = size_of(path)
            total += size
            print("%8.1f GB  %s" % (size / 1e9, path))
            if delete:
                try:
                    shutil.rmtree(path)
                except OSError as error:
                    failed = True
                    print("          not deleted: %s" % error)
    verb = "Deleted" if delete else "Found"
    print("%s %.1f GB of build output." % (verb, total / 1e9))
    if not delete and total:
        print("Run with --delete to remove it; the next cargo build makes it again.")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
