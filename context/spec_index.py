#!/usr/bin/env python3
"""Print the index by source of the spec's decisions table.

The decisions table (`SPECS-decisions.md`, section 3 of `SPECS.md`, with
the rows that wait for a release in the files of `SPECS-decisions/`) names,
in its Source column, the questions (Q, or a package question written
P<package>.<n>), legacy rows (L) and design rows (D) each decision comes
from. This prints the other direction: each source with the decisions that
carry it. It is printed, never committed, so parallel branches that add
decisions never conflict over it.

    python3 context/spec_index.py            # the whole index
    python3 context/spec_index.py Q260 L8    # only these sources

Read-only. Standard library only.
"""

import os
import re
import subprocess
import sys

TABLE_FILE = "SPECS-decisions.md"
PENDING_DIR = "SPECS-decisions"
ROW = re.compile(r"^\|\s*(A\d+)\s*\|")
SOURCE_ID = re.compile(r"\b([QLD])(\d+)\b")
SOURCE_RANGE = re.compile(r"\b([QLD])(\d+)\s*(?:-|–|to)\s*([QLD])(\d+)\b")
PACKAGE_ID = re.compile(r"\bP(\d+)\.(\d+)\b")
PACKAGE_RANGE = re.compile(r"\bP(\d+)\.(\d+)\s*(?:-|–|to)\s*P(\d+)\.(\d+)\b")
GROUPS = (("Q", "Questions"), ("P", "Package questions"), ("L", "Legacy rows"),
          ("D", "Design rows"))


def sources_of(cell):
    """Every Q, L or D number and package question in a Source cell, ranges
    expanded. A package question's number is the pair (package, number).

    A range of package questions is expanded within one package (`P52.1` to
    `P52.3`). Across packages (`P52.9` to `P53.2`) only its two ends are sources:
    nothing here says how many questions package 52 has.
    """
    found = {(letter, int(number)) for letter, number in SOURCE_ID.findall(cell)}
    for first, low, second, high in SOURCE_RANGE.findall(cell):
        if first == second:
            found |= {(first, n) for n in range(int(low), int(high) + 1)}
    found |= {("P", (int(package), int(number))) for package, number in PACKAGE_ID.findall(cell)}
    for package, low, second, high in PACKAGE_RANGE.findall(cell):
        if package == second:
            found |= {("P", (int(package), n)) for n in range(int(low), int(high) + 1)}
    return found


def label(letter, number):
    """Q260 from ("Q", 260); a package question from ("P", (52, 1))."""
    if isinstance(number, tuple):
        return "%s%d.%d" % ((letter,) + number)
    return "%s%d" % (letter, number)


def build_index(text):
    """{(letter, number): [decision numbers]} from the decisions table."""
    index = {}
    for line in text.splitlines():
        match = ROW.match(line)
        if not match:
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 3:
            continue
        decision = int(match.group(1)[1:])
        for source in sources_of(cells[2]):
            index.setdefault(source, set()).add(decision)
    return {source: sorted(found) for source, found in index.items()}


def format_index(index, only=None):
    lines = []
    for letter, name in GROUPS:
        items = sorted(
            (number, decisions)
            for (source_letter, number), decisions in index.items()
            if source_letter == letter and (only is None or (letter, number) in only)
        )
        if items:
            lines.append("- %s: %s." % (name, ", ".join(
                "%s: %s" % (label(letter, number), " ".join("A%d" % d for d in decisions))
                for number, decisions in items
            )))
    return "\n".join(lines)


def table_text(top):
    """The decisions table and the rows waiting in `SPECS-decisions/`."""
    paths = [os.path.join(top, TABLE_FILE)]
    folder = os.path.join(top, PENDING_DIR)
    if os.path.isdir(folder):
        paths += [os.path.join(folder, name) for name in sorted(os.listdir(folder))
                  if name.endswith(".md") and name != "README.md"]
    texts = []
    for path in paths:
        with open(path, encoding="utf-8") as handle:
            texts.append(handle.read())
    return "\n".join(texts)


def main(argv):
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"],
                         capture_output=True, text=True, check=True).stdout.strip()
    index = build_index(table_text(top))
    only = None
    if argv:
        only = set()
        for arg in argv:
            only |= sources_of(arg)
    print(format_index(index, only) or "no decision names those sources")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
