#!/usr/bin/env python3
"""Check or rewrite the golden digests (SPECS.md 13.8).

    python3 context/golden_digests.py            compare, exit 1 on a difference
    python3 context/golden_digests.py --write    rewrite crates/sim/golden-digests.txt

It builds `mech-harness` with `cargo build -p harness --locked`, runs
`mech-harness scenario NAME` for every name `scenario --list` gives, in that
order, and joins what they print. That is what the CI step "Golden scenarios"
does. The committed file changes only on purpose, in the pull request that
changes the rule or the number, after `SPECS.md` (context/balance/README.md).
Needs Python 3 and cargo only.
"""
import difflib
import os
import subprocess
import sys

GOLDEN = os.path.join("crates", "sim", "golden-digests.txt")


def run(*args):
    return subprocess.run(args, check=True, stdout=subprocess.PIPE).stdout.decode("utf-8")


def produce(harness):
    lines = []
    for name in run(harness, "scenario", "--list").split():
        lines += run(harness, "scenario", name).splitlines()
    return lines


def main(argv):
    if argv not in ([], ["--write"]):
        print(__doc__)
        return 2
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    os.chdir(root)
    subprocess.run(["cargo", "build", "-p", "harness", "--locked"], check=True)
    target = os.environ.get("CARGO_TARGET_DIR") or "target"
    harness = os.path.join(target, "debug", "mech-harness" + (".exe" if os.name == "nt" else ""))
    new = produce(harness)
    with open(GOLDEN, encoding="utf-8", newline="") as handle:
        old = handle.read().splitlines()
    if new == old:
        print("OK: %d lines match %s" % (len(new), GOLDEN))
        return 0
    if argv == ["--write"]:
        with open(GOLDEN, "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(new) + "\n")
        print("Wrote %s: %d lines (was %d)" % (GOLDEN, len(new), len(old)))
        return 0
    diff = list(difflib.unified_diff(old, new, GOLDEN, "this build", lineterm="", n=0))
    print("\n".join(diff[:40]))
    print("FAIL: %d changed lines; --write rewrites the file" % sum(
        1 for line in diff if line[:1] in "+-" and line[:3] not in ("+++", "---")))
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
