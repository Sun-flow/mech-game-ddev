#!/usr/bin/env python3
"""Rule-book check for this repository.

Needs only Python 3 and git. Changes nothing. Exits 1 on any failure;
warnings are printed but never change the exit code.
Run from anywhere inside the repository:  python3 context/check.py

Checks 1 to 9 are numbered as in brief B10.4:
  (1) spec before code   (2) links and imports   (3) index covers context/
  (4) definition-of-done IDs   (5) question rows   (5b) L rows   (6) entry and
  work file names   (7) local default branch   (8) decisions   (9) spikes/
  mentions
A question is a Q number or a package question, P<package>.<n>; its row is in
a file of context/open-questions/ or in context/questions-answered.md.
Added later:
  (10) word limits from the "Limit" column of the context/README.md index:
       a row with no limit FAILs; an always-read file (imported by AGENTS.md)
       over its limit FAILs, above 80% of it warns; any other file warns
  (11) context/status.md items are dated (YYYY-MM-DD) and not stale (warnings)
  (12) entry names in context/playtests/, context/balance/, context/releases/
  (13) every AGENTS.md has a CLAUDE.md beside it
  (14) the merge=union files hold no row number, row or heading twice
  (15) A, Q and package-question numbers claimed in work files or written on
       open branches are not claimed or written twice, and a claimed one is
       not already used on the default branch; prints the next free numbers.
       An open branch whose tip is an ancestor of HEAD is this branch's own
       copy, or one it is built on, and is not another branch; the numbers
       that two branches of a stack already shared where they parted are the
       same rows, not two claims
  (16) files this branch shares with other open branches (warnings)
  (17) this branch and another open branch both change the simulation:
       `Sim: yes` in the work file, or a change under crates/sim/src/
       (warnings)
  (18) the files of patch-notes/ are named like log entries and hold valid
       rows; a branch adds no row to an Unreleased section of PATCH_NOTES.md
       (a release branch is exempt: `release-*`, or any branch that adds a
       record in context/releases/)
  (19) context/open-questions.md holds no rows; each file of
       context/open-questions/ sits directly in it, is named P<package>.md
       or for its subject and holds only its own package's rows or Q rows
       (in a package's file, only the Q rows older than the rule); no number
       has a leading zero; no row is in two files, or both open and
       answered; the folder's README.md holds no table row
  (20) new decision rows and answered-question rows are written in one file
       per branch, in SPECS-decisions/ and context/questions-answered/, named
       like log entries: each file holds only rows of its kind, no row is in
       two files or also in the gathered file, and a branch adds no row to
       SPECS-decisions.md or context/questions-answered.md itself (a release
       branch gathers them and is exempt, as in check 18)
  (21) merging the default branch, or another open branch, into this one
       would conflict in a file this branch changes, or the default branch
       and this one both change a merge=union file, which GitHub's own merge
       does not join (warnings); read from commits, not the working tree
Checks 15 to 18, 20 and 21 read only what the last `git fetch` brought.
"""

import datetime
import os
import re
import subprocess
import sys

SPEC_FILE = "SPECS.md"
DECISIONS_FILE = "SPECS-decisions.md"
UNION_FILES = (
    "PATCH_NOTES.md", DECISIONS_FILE, "context/questions-answered.md", "context/brief.md",
)
CLAIM_LINE = re.compile(r"^\s*-\s*Numbers:\s*(.*)$", re.MULTILINE)
CLAIM_ID = re.compile(r"\b[AQ]\d+\b")
# A package question: P, the package number, a dot and a number (P52.1). A
# definition-of-done item of the process group (P5) never has the dot.
PACKAGE_QUESTION = r"P\d+\.\d+"
QUESTION_ID = re.compile(r"\bQ\d+\b|\b%s\b" % PACKAGE_QUESTION)
PACKAGE_MENTION = re.compile(r"\b%s\b" % PACKAGE_QUESTION)
# After P and a number, what shows it is not a definition-of-done item: the
# second number of a package question, or the name of a package's file.
NOT_A_DOD_ITEM = r"(?!\.\d|\.md\b)"
QUESTIONS_FILE = "context/open-questions.md"
QUESTIONS_DIR = "context/open-questions"
ANSWERED_FILE = "context/questions-answered.md"
PACKAGE_FILE = re.compile(r"^P(0|[1-9]\d*)\.md$")
PADDED_PACKAGE_FILE = re.compile(r"^P0\d+\.md$")
LOWER_PACKAGE_FILE = re.compile(r"^p\d+\.md$")
# The last Q number written before questions were numbered by package
# (2026-12-20). In a package's file a Q row up to this one is a row that was
# there before the rule; a higher one should have been a package question.
LAST_Q_BEFORE_PACKAGE_NUMBERS = 411
SUBJECT_FILE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*\.md$")
SIM_LINE = re.compile(r"^\s*-\s*Sim:\s*(\w+)", re.MULTILINE)
SIM_CODE = "crates/sim/src/"
PATCH_NOTES_DIR = "patch-notes"
DECISIONS_DIR = "SPECS-decisions"
ANSWERED_DIR = "context/questions-answered"
DECISION_ID = re.compile(r"^A\d+$")
CODE_BASENAMES = {"Cargo.toml", "Cargo.lock", "build.rs"}
SPIKES_PREFIX = "spikes/"
CONTEXT = "context"
ID_SCAN_SKIP = {"context/brief.md", "context/check.py", "context/test_check.py",
                "context/test_spec_index.py"}
LOG_NAME = re.compile(r"^\d{4}-\d{2}-\d{2}-\d{4}-[a-z0-9]+(?:-[a-z0-9]+)*\.md$")
WORK_NAME = re.compile(r"^[A-Za-z0-9._-]+\.md$")
MD_LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
ROW_ID = re.compile(r"^\|\s*(%s|[A-Z]{1,2}\d+)\s*\|" % PACKAGE_QUESTION)
DATED_ENTRY_NAME = re.compile(r"^\d{4}-\d{2}-\d{2}-[a-z0-9]+(?:-[a-z0-9]+)*\.md$")
RELEASE_NAME = re.compile(r"^\d+\.\d+\.\d+(?:-[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*)?\.md$")
LIMIT_CELL = re.compile(
    r"^(?P<n>\d[\d,]*)\s+words"
    r"(?P<per>\s+per\s+entry)?"
    r"(?:\s*;\s*README\s+(?P<m>\d[\d,]*)\s+words)?"
    r"(?:\s*:\s*(?P<reason>.*))?$",
    re.IGNORECASE,
)
NO_LIMIT_CELL = re.compile(r"^no\s+limit(?:\s*:\s*(?P<reason>.*))?$", re.IGNORECASE)
NEAR_LIMIT = 0.8
STALE_DAYS = 14
STATUS_HEADINGS = ("works", "current release", "known problems")
STATUS_DATE = re.compile(r"\((\d{4}-\d{2}-\d{2})\)")
SHOW_UNDATED = 5
SHOW_LARGEST = 3


# ---------------------------------------------------------------- pure logic


def is_code_path(path):
    """True for a path the spec-before-code rule protects."""
    if path.startswith(SPIKES_PREFIX):
        return False
    base = path.rsplit("/", 1)[-1]
    return path.startswith("src/") or path.endswith(".rs") or base in CODE_BASENAMES


def commit_order_violations(commits):
    """Check 1, on plain data so it can be tested.

    `commits` is a list of dicts in topological order (parents first), each
    with `sha`, `parents` (list of shas) and `changes` (list of
    (status, path) pairs; empty for merge commits). Parents that are not in
    the list are the baseline or older and count as "no spec yet".

    A commit may touch a protected path only if one of its ancestors added
    SPECS.md in a commit that touched nothing else. Returns a list of
    human-readable violations.
    """
    spec_ok = {}
    violations = []
    for commit in commits:
        sha = commit["sha"]
        inherited = any(spec_ok.get(parent, False) for parent in commit["parents"])
        paths = [path for _status, path in commit["changes"]]
        code_paths = [path for path in paths if is_code_path(path)]
        adds_spec = any(
            status.startswith("A") and path == SPEC_FILE
            for status, path in commit["changes"]
        )
        if code_paths and not inherited:
            violations.append(
                "%s touches %s before %s was committed alone"
                % (sha[:9], ", ".join(sorted(code_paths)[:3]), SPEC_FILE)
            )
        if adds_spec and not inherited:
            if len(paths) == 1:
                spec_ok[sha] = True
                continue
            violations.append(
                "%s adds %s together with %d other file(s); it must be committed alone"
                % (sha[:9], SPEC_FILE, len(paths) - 1)
            )
        spec_ok[sha] = inherited
    return violations


def sanitize_branch(branch):
    """A branch's work-file stem: other characters become '-'."""
    return re.sub(r"[^A-Za-z0-9._-]", "-", branch)


def expand_ids(text, id_pattern):
    """All IDs in `text`, with ranges such as UN1-UN3 expanded.

    A range of package questions (P52.1 to P52.12) is not a range of IDs.
    """
    found = set(id_pattern.findall(text))
    range_pattern = re.compile(
        r"\b([A-Z]{1,2})(\d+)\s*(?:-|\u2013|to)\s*([A-Z]{1,2})(\d+)\b"
        + NOT_A_DOD_ITEM
    )
    for first_prefix, low, second_prefix, high in range_pattern.findall(text):
        if first_prefix == second_prefix and id_pattern.fullmatch(first_prefix + low):
            for number in range(int(low), int(high) + 1):
                found.add("%s%d" % (first_prefix, number))
    return found


def dod_id_pattern(prefixes):
    """Check 4: the pattern of a definition-of-done ID with one of `prefixes`.

    P52.1 is a package question and P52.md its file, so neither mentions an
    item P52; no other prefix is followed by a dot and a number.
    """
    longest_first = sorted(prefixes, key=len, reverse=True)
    parts = [prefix + r"\d+" + (NOT_A_DOD_ITEM if prefix == "P" else "")
             for prefix in longest_first]
    return re.compile(r"\b(?:%s)\b" % "|".join(parts))


def strip_code(text):
    """Remove fenced and indented code blocks and inline code spans."""
    kept = []
    in_fence = False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence or line.startswith("    "):
            continue
        kept.append(re.sub(r"`[^`]*`", "", line))
    return "\n".join(kept)


def strip_fences_and_spans(text):
    """Remove fenced code blocks and inline code spans, and keep lines
    indented by four spaces: in a nested list they are prose, not code."""
    return re.sub(r"`[^`\n]*`", "", strip_fences(text))


def rows_missing_decision(text):
    """IDs of table rows whose table has a Decision column that is empty."""
    missing = []
    decision_index = None
    for line in text.splitlines():
        if not line.startswith("|"):
            decision_index = None
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if decision_index is None:
            lowered = [cell.lower() for cell in cells]
            hits = [i for i, cell in enumerate(lowered) if "decision" in cell]
            decision_index = hits[-1] if hits else -1
            continue
        if decision_index < 0 or set(cells[0]) <= set("-: "):
            continue
        if decision_index >= len(cells) or not cells[decision_index]:
            missing.append(cells[0])
    return missing


def table_rows(text):
    """Split Markdown tables into (header cells, [data row cells]) pairs."""
    tables = []
    current = None
    for line in strip_fences(text).splitlines():
        if not line.startswith("|"):
            current = None
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if current is None:
            current = (cells, [])
            tables.append(current)
        elif not all(set(cell) <= set("-: ") for cell in cells):
            current[1].append(cells)
    return tables


def strip_fences(text):
    """Remove fenced code blocks only (tables and lists stay as written)."""
    kept = []
    in_fence = False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if not in_fence:
            kept.append(line)
    return "\n".join(kept)


def word_count(text):
    """Words as whitespace-separated tokens of the whole file."""
    return len(text.split())


def parse_limit_cell(cell):
    """Check 10: read one Limit cell.

    Returns a dict: {"limit": N or None (no limit), "readme": M or None,
    "per_entry": bool}, or None when the cell is empty or malformed.
    """
    text = cell.strip().strip("`").strip()
    match = NO_LIMIT_CELL.match(text)
    if match:
        return {"limit": None, "readme": None, "per_entry": False}
    match = LIMIT_CELL.match(text)
    if not match:
        return None
    readme = match.group("m")
    return {
        "limit": int(match.group("n").replace(",", "")),
        "readme": int(readme.replace(",", "")) if readme else None,
        "per_entry": bool(match.group("per")),
    }


def index_limits(readme_text):
    """Check 10: the limits of the index table in context/README.md.

    Returns (has_column, limits, problems). `limits` maps each index entry
    (a file such as `todo.md` or a folder such as `log/`) to its parsed
    cell; `problems` lists rows with a missing or malformed Limit cell.
    """
    limits = {}
    problems = []
    has_column = False
    for header, rows in table_rows(readme_text):
        names = [cell.strip("*_ ").lower() for cell in header]
        if "limit" not in names:
            continue
        has_column = True
        column = names.index("limit")
        for cells in rows:
            entries = re.findall(r"`([^`]+)`", cells[0])
            if not entries:
                continue
            label = ", ".join(entries)
            cell = cells[column] if column < len(cells) else ""
            parsed = parse_limit_cell(cell)
            if not cell.strip():
                problems.append("index row %s has no Limit cell" % label)
                continue
            if parsed is None:
                problems.append(
                    "index row %s has a malformed Limit cell %r: write '<N> words: reason', "
                    "'<N> words per entry; README <M> words: reason' or 'no limit: reason'"
                    % (label, cell)
                )
                continue
            for entry in entries:
                if (parsed["per_entry"] or parsed["readme"]) and not entry.endswith("/"):
                    problems.append(
                        "index row %s gives a per-entry or README limit, but %s is a file"
                        % (label, entry)
                    )
                limits[entry] = parsed
    return has_column, limits, problems


def limit_for(relative, limits):
    """The index entry and limit that cover a path relative to context/.

    Returns (entry, limit, is_entry) or None when no row covers it or the
    row says no limit. A file row wins over a folder row; the deepest folder
    wins. In a folder only Markdown files are measured; the folder's own
    README.md takes the README limit when there is one.
    """
    if relative in limits:
        parsed = limits[relative]
        if parsed["limit"] is None:
            return None
        return relative, parsed["limit"], False
    folders = [entry for entry in limits if entry.endswith("/") and relative.startswith(entry)]
    if not folders or not relative.endswith(".md"):
        return None
    folder = max(folders, key=len)
    parsed = limits[folder]
    if parsed["limit"] is None:
        return None
    if relative == folder + "README.md":
        return relative, parsed["readme"] or parsed["limit"], False
    return folder, parsed["limit"], True


def imported_files(agents_text):
    """Files that every session reads: the `@context/...` lines of AGENTS.md."""
    return [line[1:].strip() for line in agents_text.splitlines()
            if line.startswith("@" + CONTEXT + "/")]


def size_findings(sizes, limits, always_read):
    """Check 10 on plain data.

    `sizes` maps paths relative to context/ to word counts; `always_read`
    lists paths relative to context/. Returns (failures, warnings, summary).
    Entries of one folder over their limit give one warning per folder.
    """
    failures, warnings, summary = [], [], []
    over_by_folder = {}
    for relative in sorted(sizes):
        found = limit_for(relative, limits)
        if found is None:
            continue
        entry, limit, is_entry = found
        count = sizes[relative]
        path = CONTEXT + "/" + relative
        if relative in always_read:
            if count > limit:
                failures.append("%s is %d words, over its limit of %d; remove or move "
                                "content, never compress it" % (path, count, limit))
            elif count > NEAR_LIMIT * limit:
                warnings.append("%s is %d of %d words, near its limit" % (path, count, limit))
        elif count > limit:
            if is_entry:
                over_by_folder.setdefault(entry, []).append((count, relative))
            else:
                warnings.append("%s is %d words, over its limit of %d" % (path, count, limit))
    for folder in sorted(over_by_folder):
        over = sorted(over_by_folder[folder], reverse=True)
        largest = ", ".join("%s (%d)" % (name[len(folder):], count)
                            for count, name in over[:SHOW_LARGEST])
        warnings.append("%d entr%s in %s/%s over the %d-word limit per entry; largest: %s"
                        % (len(over), "y is" if len(over) == 1 else "ies are", CONTEXT,
                           folder, limits[folder]["limit"], largest))
    total_words = total_limit = 0
    for relative in always_read:
        found = limit_for(relative, limits)
        if relative not in sizes:
            continue
        if found is None:
            summary.append("  %s/%s: %d words, no limit in the index"
                           % (CONTEXT, relative, sizes[relative]))
            continue
        summary.append("  %s/%s: %d of %d words" % (CONTEXT, relative, sizes[relative], found[1]))
        total_words += sizes[relative]
        total_limit += found[1]
    if summary:
        summary.append("  Total: %d of %d words" % (total_words, total_limit))
    return failures, warnings, summary


def status_items(text):
    """Check 11: items under the Works, Current release and Known problems
    headings of status.md: top-level `- ` list items (with their indented
    continuation lines) and table data rows."""
    items = []
    in_section = False
    table_started = False
    current = None
    for line in strip_fences(text).splitlines():
        if line.startswith("#"):
            if current is not None:
                items.append(current)
                current = None
            title = line.lstrip("#").strip().lower()
            in_section = any(title.startswith(name) for name in STATUS_HEADINGS)
            table_started = False
            continue
        if not in_section:
            continue
        if line.startswith("- "):
            if current is not None:
                items.append(current)
            current = line[2:].strip()
            continue
        if current is not None and line.startswith((" ", "\t")) and line.strip():
            current += " " + line.strip()
            continue
        if current is not None:
            items.append(current)
            current = None
        if line.startswith("|"):
            cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
            if not table_started:
                table_started = True
            elif not all(set(cell) <= set("-: ") for cell in cells):
                items.append(" | ".join(cells))
        else:
            table_started = False
    if current is not None:
        items.append(current)
    return items


def status_findings(text, today, moved_since):
    """Check 11 on plain data: warnings for undated and stale items.

    `today` is a datetime.date; `moved_since(date)` says whether the default
    branch has commits after that date.
    """
    warnings = []
    undated = []
    stale = []
    for item in status_items(text):
        dates = []
        for found in STATUS_DATE.findall(item):
            try:
                dates.append(datetime.datetime.strptime(found, "%Y-%m-%d").date())
            except ValueError:
                pass
        label = item if len(item) <= 60 else item[:57] + "..."
        if not dates:
            undated.append(label)
            continue
        seen = max(dates)
        if (today - seen).days > STALE_DAYS and moved_since(seen):
            stale.append((seen, label))
    for label in undated[:SHOW_UNDATED]:
        warnings.append("context/status.md item has no (YYYY-MM-DD) date: \"%s\"" % label)
    if len(undated) > SHOW_UNDATED:
        warnings.append("context/status.md has %d more undated item(s)"
                        % (len(undated) - SHOW_UNDATED))
    if stale:
        seen, label = min(stale)
        warnings.append(
            "context/status.md has %d item(s) dated more than %d days ago while the default "
            "branch has moved since; oldest %s: \"%s\". Check each, then re-date or remove it"
            % (len(stale), STALE_DAYS, seen.isoformat(), label)
        )
    return warnings


def entry_name_problem(folder, name):
    """Check 12: a message if `name` is wrong for `folder`, else None."""
    if name == "README.md":
        return None
    if folder in ("playtests", "balance") and not DATED_ENTRY_NAME.match(name):
        return "is not named YYYY-MM-DD-<slug>.md"
    if folder == "releases" and not RELEASE_NAME.match(name):
        return "is not named MAJOR.MINOR.PATCH[-suffix].md"
    return None


def agents_without_claude(paths):
    """Check 13: AGENTS.md files with no CLAUDE.md in the same folder."""
    present = set(paths)
    missing = []
    for path in sorted(present):
        if path == "AGENTS.md" or path.endswith("/AGENTS.md"):
            beside = path[: -len("AGENTS.md")] + "CLAUDE.md"
            if beside not in present:
                missing.append(path)
    return missing


def union_damage(text):
    """Check 14, on plain text: what a bad union merge leaves in a file.

    A row number (`| A12 |`) twice anywhere, or the same heading, table row
    or paragraph line twice within one section. Returns problem strings.
    """
    problems = []
    seen_ids = {}
    seen_headings = {}
    section_lines = {}
    parent = None
    for number, line in enumerate(strip_fences(text).splitlines(), 1):
        stripped = line.strip()
        if not stripped:
            continue
        if stripped.startswith("#"):
            level = len(stripped) - len(stripped.lstrip("#"))
            if level <= 2:
                parent = stripped
                key = stripped
            else:
                key = (parent, stripped)
            if key in seen_headings:
                problems.append("line %d repeats heading %r (first on line %d)"
                                % (number, stripped, seen_headings[key]))
            seen_headings.setdefault(key, number)
            section_lines = {}
            continue
        match = ROW_ID.match(stripped)
        if match:
            row = match.group(1)
            if row in seen_ids:
                problems.append("line %d repeats row %s (first on line %d)"
                                % (number, row, seen_ids[row]))
            seen_ids.setdefault(row, number)
        if set(stripped) <= set("|-: ") or len(stripped) < 20:
            continue
        if stripped in section_lines and not match:
            problems.append("line %d repeats line %d" % (number, section_lines[stripped]))
        section_lines.setdefault(stripped, number)
    return problems


def parse_claims(work_text):
    """The A and Q numbers a work file's `Numbers:` line reserves."""
    claimed = set()
    for cell in CLAIM_LINE.findall(work_text):
        claimed |= expand_ids(cell, CLAIM_ID)
    return claimed


def is_package_question(item):
    return re.fullmatch(PACKAGE_QUESTION, item) is not None


def question_rows(text):
    """The question numbers with a table row in `text`: Q rows and package
    questions. A row inside a fenced block is an example, not a row."""
    rows = set()
    for line in strip_fences(text).splitlines():
        match = ROW_ID.match(line)
        if match and QUESTION_ID.fullmatch(match.group(1)):
            rows.add(match.group(1))
    return rows


def missing_question_rows(text, home_rows):
    """Check 5, on plain data: the questions `text` mentions with no row.

    A Q number counts wherever it stands; a package question in a code span
    or a fenced block is an example, not a mention. One on a line indented
    by four spaces is a mention, as an item of a nested list is.
    """
    mentioned = set(re.findall(r"\bQ\d+\b", text))
    mentioned |= set(PACKAGE_MENTION.findall(strip_fences_and_spans(text)))
    return sorted(mentioned - home_rows, key=id_sort_key)


def has_leading_zero(item):
    """Whether a number of a question is zero-padded: Q0412, P052.1, P52.01."""
    return re.search(r"(?<!\d)0\d", item) is not None


def question_file_name_problem(name):
    """Check 19: what is wrong with the name of a file of
    context/open-questions/, given relative to the folder, or None."""
    if "/" in name:
        return "is in a sub-folder: a file of questions sits directly in %s/" % QUESTIONS_DIR
    if PADDED_PACKAGE_FILE.match(name):
        return ("writes its package number with a leading zero: it is named P%d.md"
                % int(name[1:-3]))
    if LOWER_PACKAGE_FILE.match(name):
        return "is a package's file in lower case: it is named %s" % name.capitalize()
    if not PACKAGE_FILE.match(name) and not SUBJECT_FILE.match(name):
        return "is not named P<package>.md or <subject-in-lower-case>.md"
    return None


def question_row_problem(row, package):
    """Check 19: what is wrong with row number `row` in a file whose package
    number is `package` (None in a subject's file), or None."""
    if re.fullmatch(r"Q\d+", row):
        if has_leading_zero(row):
            return "is written with a leading zero"
        if package is not None and int(row[1:]) > LAST_Q_BEFORE_PACKAGE_NUMBERS:
            return ("is a Q number in a package's file: only the rows up to Q%d, written "
                    "before the rule, keep one there, and a new one is numbered P%s.<n>"
                    % (LAST_Q_BEFORE_PACKAGE_NUMBERS, package))
        return None
    if not is_package_question(row):
        return "is not a question number"
    if has_leading_zero(row):
        return "is written with a leading zero"
    if row.split(".")[0] != "P%s" % package:
        return "belongs in %s.md" % row.split(".")[0]
    return None


def open_question_findings(files, explainer_text, answered_rows):
    """Check 19, on plain data.

    `files`: {file name, relative to the folder: text} of
    context/open-questions/, its README.md included; `explainer_text`:
    context/open-questions.md; `answered_rows`: the rows of
    questions-answered.md. Returns problem strings.
    """
    problems = []
    stray = sorted(question_rows(explainer_text), key=id_sort_key)
    if stray:
        problems.append(
            "%s holds %d row(s), %s: a question goes in a file of %s/ (its README.md)"
            % (QUESTIONS_FILE, len(stray), ", ".join(stray[:5]), QUESTIONS_DIR))
    first_file = {}
    for name in sorted(files):
        path = "%s/%s" % (QUESTIONS_DIR, name)
        if name == "README.md":
            if any(line.startswith("|") for line in strip_fences(files[name]).splitlines()):
                problems.append(
                    "%s holds a table row outside its indented Format example: a question "
                    "goes in its package's or its subject's file" % path)
            continue
        name_problem = question_file_name_problem(name)
        if name_problem:
            problems.append("%s %s" % (path, name_problem))
        if "/" in name:
            continue
        match = PACKAGE_FILE.match(name)
        package = match.group(1) if match else None
        rows = []
        for line in strip_fences(files[name]).splitlines():
            match = ROW_ID.match(line)
            if match:
                rows.append(match.group(1))
        if not rows:
            problems.append("%s holds no row: a file is deleted when its last row goes" % path)
        for row in rows:
            row_problem = question_row_problem(row, package)
            if row_problem:
                problems.append("%s: row %s %s" % (path, row, row_problem))
            if row in first_file:
                where = "there twice" if first_file[row] == name else "also in %s" % first_file[row]
                problems.append("%s: row %s is %s" % (path, row, where))
            first_file.setdefault(row, name)
            if row in answered_rows:
                problems.append("%s: row %s is also in %s; an answered question leaves its file"
                                % (path, row, ANSWERED_FILE))
    return problems


def row_ids(text):
    """The number of each table row of `text` that starts with one, in order."""
    return [match.group(1) for match in map(ROW_ID.match, text.splitlines()) if match]


def pending_row_findings(gathered, folder, files, gathered_rows, added_to_gathered, is_row_id):
    """Check 20 on one folder of rows waiting for a release, on plain data.

    `gathered`: the file the release gathers them into; `files`: {name: text}
    of the folder, README.md included; `gathered_rows`: the row numbers that
    file holds; `added_to_gathered`: those this branch added to it;
    `is_row_id`: whether a number is of the kind the folder holds. Returns
    problem strings.
    """
    problems = []
    seen = {}
    for name, text in sorted(files.items()):
        where = "%s/%s" % (folder, name)
        if name == "README.md":
            continue
        if not LOG_NAME.match(name):
            problems.append("%s is not named like a log entry, YYYY-MM-DD-HHMM-<slug>.md" % where)
        found = row_ids(text)
        if not found:
            problems.append("%s holds no row" % where)
        for item in found:
            if not is_row_id(item):
                problems.append("%s: row %s does not belong in %s/" % (where, item, folder))
            if item in seen:
                problems.append("%s: row %s is also in %s/%s" % (where, item, folder, seen[item]))
            elif item in gathered_rows:
                problems.append("%s: row %s is also in %s; to change a gathered row, edit it there"
                                % (where, item, gathered))
            seen.setdefault(item, name)
    if added_to_gathered:
        problems.append(
            "%s: this branch adds row(s) %s; put them in a file of %s/ named like your log entry "
            "instead (%s/README.md)"
            % (gathered, ", ".join(sorted(added_to_gathered, key=id_sort_key)), folder, folder))
    return problems


def merge_conflicts(output):
    """The paths `git merge-tree --write-tree --name-only` names as
    conflicted: the lines after the tree's ID, up to the first empty line."""
    paths = []
    for line in output.splitlines()[1:]:
        if not line.strip():
            break
        paths.append(line.strip())
    return paths


def merge_findings(conflicts, union_both):
    """Check 21, on plain data. `conflicts`: {other: [paths]} that merging
    `other` into this branch would conflict in; `union_both`: {other:
    [paths]} of merge=union files both sides changed. `other` is the default
    branch's remote name or an open branch. Returns warning strings."""
    def shown(paths):
        return ", ".join(paths[:5]) + (" and %d more" % (len(paths) - 5) if len(paths) > 5 else "")

    warnings = []
    for other, paths in sorted(conflicts.items()):
        if paths:
            warnings.append("merging %s into this branch conflicts in %s: whichever merges second "
                            "merges the default branch and settles these by hand" % (other, shown(paths)))
    for other, paths in sorted(union_both.items()):
        if paths:
            warnings.append("%s and this branch both change %s, which git joins and GitHub's merge "
                            "does not: merge the default branch here before asking for a merge"
                            % (other, shown(paths)))
    return warnings


def other_open_branches(open_branches, here, merged_here):
    """Check 15: the open branches whose numbers are another branch's.

    `open_branches`: {branch: anything}; `here`: this branch's name;
    `merged_here`: the branches whose tip is an ancestor of HEAD. This
    branch's own remote copy is left out by name, and by ancestry where the
    names differ (a detached HEAD, a local branch named otherwise); so is an
    open branch this one is built on, whose rows are this branch's too.
    """
    return {branch: value for branch, value in open_branches.items()
            if branch != here and branch not in merged_here}


def without_shared(others, shared):
    """Check 15: `others` ({branch: numbers it claims or writes}) without the
    numbers each branch has from the history it shares with this one.

    `shared`: {branch: numbers with a row where that branch and this one
    parted}. A branch built on this one carries this one's rows: they are one
    claim, also once this branch has moved on or the other has.
    """
    return {branch: numbers - shared.get(branch, set()) for branch, numbers in others.items()}


def branch_name(abbreviated, environment):
    """The branch being checked. On a pull request, CI checks out a merge
    commit with no branch, and GITHUB_HEAD_REF names the pull request's own."""
    if abbreviated == "HEAD":
        return environment.get("GITHUB_HEAD_REF") or abbreviated
    return abbreviated


def claim_findings(own, others, used_on_main, added_here):
    """Check 15, on plain data.

    `own`: this branch's claimed numbers; `others`: {branch: numbers it
    claims or writes}; `used_on_main`: numbers with a row on the default
    branch; `added_here`: rows this branch adds. A number this branch writes
    counts like a claim against the other branches; a package question
    needs no claim, as its package number is one. Returns (failures,
    warnings).
    """
    failures = []
    warnings = []
    for branch, theirs in sorted(others.items()):
        both = sorted((own | added_here) & theirs, key=id_sort_key)
        if both:
            failures.append("this branch and %s both claim or write %s"
                            % (branch, ", ".join(both)))
    taken = sorted(own & used_on_main, key=id_sort_key)
    if taken:
        failures.append("this branch claims %s, already used on the default branch"
                        % ", ".join(taken))
    unclaimed = sorted((item for item in added_here - own if not is_package_question(item)),
                       key=id_sort_key)
    if unclaimed:
        warnings.append("this branch adds %s without claiming it in its work file's Numbers: line"
                        % ", ".join(unclaimed))
    return failures, warnings


def next_free(letter, used):
    """The number after the highest of `letter` in `used`, as an ID."""
    numbers = [int(item[1:]) for item in used if item.startswith(letter) and item[1:].isdigit()]
    return "%s%d" % (letter, max(numbers, default=0) + 1)


def id_sort_key(item):
    """Orders A12, Q7 and P52.3 by letters, then number, then second number."""
    match = re.fullmatch(r"([A-Z]*)(\d+)(?:\.(\d+))?", item)
    if not match:
        return (item, 0, 0)
    return (match.group(1), int(match.group(2)), int(match.group(3) or 0))


def overlap_findings(own_files, others):
    """Check 16, on plain data: files this branch shares with other open branches.

    `others`: {branch: set of changed paths}. Work files and union files are
    left out, since they never conflict. Returns warning strings.
    """
    def counted(paths):
        return {path for path in paths
                if not path.startswith("context/work/") and path not in UNION_FILES}

    mine = counted(own_files)
    warnings = []
    for branch, theirs in sorted(others.items()):
        shared = sorted(mine & counted(theirs))
        if not shared:
            continue
        shown = ", ".join(shared[:5]) + (" and %d more" % (len(shared) - 5) if len(shared) > 5 else "")
        smaller = "this branch" if len(mine) <= len(counted(theirs)) else branch
        warnings.append("%s also changes %s (%d files here, %d there): merge %s first, "
                        "and the other merges the default branch right after"
                        % (branch, shown, len(mine), len(counted(theirs)), smaller))
    return warnings


def changes_sim(work_text, changed):
    """Check 17, on plain data: whether a branch changes the simulation.

    Its work file's `Sim:` line says so, or it changes a file under
    crates/sim/src/. Returns (changes, declared): `declared` is the line's
    word in lower case, or None when the work file has no `Sim:` line.
    """
    match = SIM_LINE.search(work_text or "")
    declared = match.group(1).lower() if match else None
    touches = any(path.startswith(SIM_CODE) for path in changed)
    return (declared == "yes" or touches, declared)


def sim_findings(mine, others):
    """Check 17, on plain data: warnings for open branches that change the
    simulation alongside this one.

    `mine`: (work file text, changed paths) of this branch; `others`:
    {branch: (work file text, changed paths)}. Returns warning strings.
    """
    warnings = []
    own, declared = changes_sim(*mine)
    if mine[1] and any(path.startswith(SIM_CODE) for path in mine[1]) and declared != "yes":
        warnings.append("this branch changes %s but its work file does not say `Sim: yes`: "
                        "if the battle result changes, write it there, or CI's golden "
                        "digests fail" % SIM_CODE)
    if not own:
        return warnings
    for branch, (text, changed) in sorted(others.items()):
        if changes_sim(text, changed)[0]:
            warnings.append("%s also changes the simulation: merge one first, then the other "
                            "merges the default branch and re-runs its balance suite if it "
                            "changes numbers (setup.md, \"Parallel branches\")" % branch)
    return warnings


# ------------------------------------------------------------------ git glue


def git(*args, check=True):
    result = subprocess.run(
        ["git"] + list(args), capture_output=True, text=True, check=False
    )
    if check and result.returncode != 0:
        raise RuntimeError("git %s failed: %s" % (" ".join(args), result.stderr.strip()))
    return result.stdout


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def setup_fact(label):
    match = re.search(r"%s:\s*`([^`]+)`" % re.escape(label), read("context/setup.md"))
    return match.group(1) if match else None


def extra_baselines():
    """Commits that setup.md lists as 'Also treated as baseline'."""
    found = re.findall(r"Also treated as baseline:\s*`([0-9a-f]{7,40})`", read("context/setup.md"))
    known = []
    for sha in found:
        exists = subprocess.run(
            ["git", "cat-file", "-e", sha + "^{commit}"], capture_output=True, check=False
        ).returncode == 0
        if exists:
            known.append(sha)
    return known


def parse_commit_log(out):
    """Commits from `git log --format=%x01%H %P --name-status`: a list of
    dicts with `sha`, `parents` and `changes`, in the order given. A merge
    commit has no changes, as git prints none for it."""
    commits = []
    for block in out.split("\x01")[1:]:
        head, _, rest = block.partition("\n")
        sha, *parents = head.split()
        changes = []
        if len(parents) <= 1:
            for row in rest.splitlines():
                if "\t" in row:
                    status, path = row.split("\t", 1)
                    changes.append((status, path))
        commits.append({"sha": sha, "parents": parents, "changes": changes})
    return commits


def load_commits(baseline):
    """Every commit after the baseline, parents first, read in one call."""
    refs = ["HEAD", "--remotes=origin"]
    excluded = ["^" + sha for sha in [baseline] + extra_baselines()]
    return parse_commit_log(git(
        "log", "--topo-order", "--reverse", "--format=%x01%H %P", "--name-status",
        "--no-renames", "--root", *refs, *excluded))


def tracked_and_new_files(prefix=None):
    out = git("ls-files", "--cached", "--others", "--exclude-standard")
    files = [path for path in out.splitlines() if os.path.exists(path)]
    if prefix:
        files = [path for path in files if path.startswith(prefix)]
    return sorted(files)


def is_text(path):
    try:
        read(path)
        return True
    except (UnicodeDecodeError, OSError):
        return False


# -------------------------------------------------------------------- checks


def check_commit_order(baseline, default_remote, failures):
    commits = load_commits(baseline)
    for violation in commit_order_violations(commits):
        failures.append("(1) " + violation)
    spec_on_default = (
        subprocess.run(
            ["git", "cat-file", "-e", "%s:%s" % (default_remote, SPEC_FILE)],
            capture_output=True, check=False,
        ).returncode == 0
    )
    head_has_spec = os.path.exists(SPEC_FILE) and bool(
        git("ls-files", SPEC_FILE).strip()
    )
    if not (spec_on_default and head_has_spec):
        for row in git("status", "--porcelain", "--untracked-files=all").splitlines():
            path = row[3:].split(" -> ")[-1].strip('"')
            if is_code_path(path):
                failures.append(
                    "(1) uncommitted change to %s before %s is on %s"
                    % (path, SPEC_FILE, default_remote)
                )


def check_links(failures):
    for path in tracked_and_new_files(CONTEXT + "/"):
        if not path.endswith(".md"):
            continue
        folder = os.path.dirname(path)
        for target in MD_LINK.findall(strip_code(read(path))):
            if re.match(r"^[a-z][a-z0-9+.-]*:", target) or target.startswith("#"):
                continue
            resolved = os.path.normpath(os.path.join(folder, target.split("#")[0]))
            if not os.path.exists(resolved):
                failures.append("(2) %s links to missing %s" % (path, target))
    for agent_file in ("AGENTS.md", "CLAUDE.md"):
        if not os.path.exists(agent_file):
            failures.append("(2) root %s is missing" % agent_file)
            continue
        for line in read(agent_file).splitlines():
            if line.startswith("@"):
                target = line[1:].strip()
                if not os.path.exists(target):
                    failures.append("(2) %s imports missing %s" % (agent_file, target))


def check_index(failures):
    readme = read("context/README.md")
    entries = set()
    for line in readme.splitlines():
        if line.startswith("|"):
            first_cell = line.strip().strip("|").split("|")[0]
            entries.update(re.findall(r"`([^`]+)`", first_cell))
    for path in tracked_and_new_files(CONTEXT + "/"):
        relative = path[len(CONTEXT) + 1:]
        covered = relative in entries or any(
            entry.endswith("/") and relative.startswith(entry) for entry in entries
        )
        if not covered:
            failures.append("(3) %s is not in the context/README.md index" % path)


def scanned_files():
    files = tracked_and_new_files(CONTEXT + "/") + tracked_and_new_files("design/")
    files += tracked_and_new_files(DECISIONS_DIR + "/")
    files += [name for name in ("AGENTS.md", "CLAUDE.md", SPEC_FILE, DECISIONS_FILE)
              if os.path.exists(name)]
    return [path for path in files if path not in ID_SCAN_SKIP and is_text(path)]


def check_ids(failures):
    dod_path = "context/definition-of-done.md"
    defined = {}
    for line in read(dod_path).splitlines():
        match = ROW_ID.match(line)
        if match:
            defined[match.group(1)] = defined.get(match.group(1), 0) + 1
    for item, count in sorted(defined.items()):
        if count > 1:
            failures.append("(4) %s is defined %d times in %s" % (item, count, dod_path))
    prefixes = {re.match(r"[A-Z]+", item).group(0) for item in defined}
    if not prefixes:
        failures.append("(4) no definition-of-done IDs found")
        return
    id_pattern = dod_id_pattern(prefixes)
    covered = set()
    for path in scanned_files():
        mentioned = expand_ids(read(path), id_pattern)
        for item in sorted(mentioned - set(defined)):
            failures.append("(4) %s mentions %s, which is not defined" % (path, item))
        if path.startswith("context/deliverables/"):
            covered |= mentioned
    for item in sorted(set(defined) - covered):
        failures.append("(4) %s is not covered by any deliverable checklist" % item)


def open_question_files(ref=None, with_readme=False):
    """{file name: text} of context/open-questions/, in the working tree or
    on `ref`. A name is relative to the folder, so a file in a sub-folder
    has a slash in its name (check 19 fails it). The folder's README.md is
    left out unless `with_readme`."""
    prefix = QUESTIONS_DIR + "/"
    if ref is None:
        names = [path[len(prefix):] for path in tracked_and_new_files(prefix)]
    else:
        listing = git("ls-tree", "-r", "--name-only", ref, prefix, check=False)
        names = [path[len(prefix):] for path in listing.splitlines()]
    files = {}
    for name in names:
        if (name == "README.md" and not with_readme) or not name.endswith(".md"):
            continue
        path = "%s/%s" % (QUESTIONS_DIR, name)
        files[name] = read(path) if ref is None else git("show", "%s:%s" % (ref, path), check=False)
    return files


def folder_files(folder, ref=None):
    """{file name: text} of the Markdown files of `folder`, in the working
    tree or on `ref`; a name is relative to the folder."""
    prefix = folder + "/"
    if ref is None:
        paths = [path for path in tracked_and_new_files(prefix) if os.path.exists(path)]
        return {path[len(prefix):]: read(path) for path in paths if path.endswith(".md")}
    listing = git("ls-tree", "-r", "--name-only", ref, prefix, check=False)
    return {path[len(prefix):]: git("show", "%s:%s" % (ref, path), check=False)
            for path in listing.splitlines() if path.endswith(".md")}


def answered_rows(ref=None):
    """The answered questions: the rows of questions-answered.md and of the
    files of context/questions-answered/ that wait for a release."""
    if ref is None:
        text = read(ANSWERED_FILE) if os.path.exists(ANSWERED_FILE) else ""
    else:
        text = git("show", "%s:%s" % (ref, ANSWERED_FILE), check=False)
    rows = question_rows(text)
    for name, content in folder_files(ANSWERED_DIR, ref).items():
        if name != "README.md":
            rows |= question_rows(content)
    return rows


def check_question_rows(failures):
    """Check 5: every question mentioned has a row, open or answered."""
    home_rows = answered_rows()
    for text in open_question_files().values():
        home_rows |= question_rows(text)
    for path in scanned_files():
        for item in missing_question_rows(read(path), home_rows):
            failures.append("(5) %s mentions %s, which has no row in %s/, %s or %s/"
                            % (path, item, QUESTIONS_DIR, ANSWERED_FILE, ANSWERED_DIR))


def check_open_questions(failures):
    """Check 19."""
    explainer = read(QUESTIONS_FILE) if os.path.exists(QUESTIONS_FILE) else ""
    answered = answered_rows()
    files = open_question_files(with_readme=True)
    for problem in open_question_findings(files, explainer, answered):
        failures.append("(19) " + problem)


def check_numbered_rows(failures, letter, homes, check_number):
    """Every mention of an ID with this letter has a row in one of its homes."""
    if isinstance(homes, str):
        homes = [homes]
    home_rows = set()
    for home in homes:
        if os.path.exists(home):
            for line in read(home).splitlines():
                match = ROW_ID.match(line)
                if match and match.group(1).startswith(letter):
                    home_rows.add(match.group(1))
    pattern = re.compile(r"\b%s\d+\b" % letter)
    for path in scanned_files():
        for item in sorted(set(pattern.findall(read(path))) - home_rows):
            failures.append(
                "(%s) %s mentions %s, which has no row in %s"
                % (check_number, path, item, " or ".join(homes))
            )


def check_names(default_remote, failures):
    for path in tracked_and_new_files("context/log/"):
        name = os.path.basename(path)
        if name != "README.md" and not LOG_NAME.match(name):
            failures.append("(6) log entry %s is not named YYYY-MM-DD-HHMM-<slug>.md" % path)
    for path in tracked_and_new_files("context/work/"):
        name = os.path.basename(path)
        if name != "README.md" and not WORK_NAME.match(name):
            failures.append("(6) work file %s has characters outside letters, digits, . _ -" % path)
    listing = git("ls-tree", "--name-only", default_remote, "context/work/", check=False)
    for path in listing.splitlines():
        if os.path.basename(path) != "README.md":
            failures.append("(6) work file %s survives on %s" % (path, default_remote))


def check_local_default(default_branch, default_remote, failures):
    exists = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", "refs/heads/" + default_branch],
        capture_output=True, check=False,
    ).returncode == 0
    if exists:
        ahead = git("rev-list", "%s..%s" % (default_remote, default_branch)).split()
        if ahead:
            failures.append(
                "(7) local %s has %d commit(s) that are not on %s"
                % (default_branch, len(ahead), default_remote)
            )


def check_decisions(failures):
    if not os.path.exists(SPEC_FILE):
        return
    for path in ("context/legacy.md", "context/design/README.md"):
        if not os.path.exists(path):
            failures.append("(8) %s exists but %s does not" % (SPEC_FILE, path))
            continue
        for row in rows_missing_decision(read(path)):
            failures.append("(8) %s row %s has no decision" % (path, row))


def check_spike_mentions(failures):
    for path in tracked_and_new_files():
        if path.startswith(SPIKES_PREFIX) or path.startswith(CONTEXT + "/"):
            continue
        if is_text(path) and SPIKES_PREFIX in read(path):
            failures.append("(9) %s mentions a path inside %s" % (path, SPIKES_PREFIX))


def check_word_limits(failures, warnings):
    """Check 10. Returns the always-read summary lines to print."""
    has_column, limits, problems = index_limits(read("context/README.md"))
    if not has_column:
        warnings.append("(10) the context/README.md index has no Limit column; "
                        "word limits are not checked")
        return []
    for problem in problems:
        failures.append("(10) " + problem)
    sizes = {}
    for path in tracked_and_new_files(CONTEXT + "/"):
        if is_text(path):
            sizes[path[len(CONTEXT) + 1:]] = word_count(read(path))
    agents = read("AGENTS.md") if os.path.exists("AGENTS.md") else ""
    always_read = [path[len(CONTEXT) + 1:] for path in imported_files(agents)]
    size_failures, size_warnings, summary = size_findings(sizes, limits, always_read)
    failures.extend("(10) " + item for item in size_failures)
    warnings.extend("(10) " + item for item in size_warnings)
    return summary


def check_status(default_remote, warnings):
    """Check 11."""
    path = "context/status.md"
    if not os.path.exists(path):
        return

    def moved_since(day):
        out = git("log", "-1", "--format=%H", "--since=%s 23:59:59" % day.isoformat(),
                  default_remote, check=False)
        return bool(out.strip())

    for warning in status_findings(read(path), datetime.date.today(), moved_since):
        warnings.append("(11) " + warning)


def check_entry_names(failures):
    """Check 12."""
    for folder in ("playtests", "balance", "releases"):
        for path in tracked_and_new_files("%s/%s/" % (CONTEXT, folder)):
            problem = entry_name_problem(folder, os.path.basename(path))
            if problem:
                failures.append("(12) %s %s" % (path, problem))


def check_agent_pairs(failures):
    """Check 13."""
    for path in agents_without_claude(tracked_and_new_files()):
        failures.append("(13) %s has no CLAUDE.md beside it" % path)


def unreleased_rows(text):
    """Check 18: the change rows of the Unreleased section of PATCH_NOTES.md."""
    match = re.search(r"^## Unreleased\s*$", text or "", re.M)
    if not match:
        return set()
    rest = text[match.end():]
    end = re.search(r"^## ", rest, re.M)
    body = rest[:end.start()] if end else rest
    return {line.strip() for line in body.splitlines()
            if line.startswith("| ") and not line.startswith(("| Type ", "| ---", "| Area "))}


def fragment_findings(name, text):
    """Check 18 on one file of patch-notes/: problem strings."""
    if name == "README.md":
        return []
    if not LOG_NAME.match(name):
        return ["is not named like a log entry, YYYY-MM-DD-HHMM-<slug>.md"]
    release = load_release()
    try:
        changes, _issues = release.read_fragments([(name, text)])
    except release.ReleaseError as error:
        return [str(error)]
    return [] if changes else ["holds no row under a `| Type | Area | Change |` header"]


def load_release():
    sys.dont_write_bytecode = True
    here = os.path.dirname(os.path.abspath(__file__))
    if here not in sys.path:
        sys.path.insert(0, here)
    import release
    return release


def check_patch_notes(default_branch, default_remote, failures):
    """Check 18."""
    for path in tracked_and_new_files(PATCH_NOTES_DIR + "/"):
        if os.path.exists(path):
            for problem in fragment_findings(os.path.basename(path), read(path)):
                failures.append("(18) %s %s" % (path, problem))
    here = current_branch()
    if (here == default_branch or is_release_branch(here, added_files(default_remote))
            or not os.path.exists("PATCH_NOTES.md")):
        return
    base = git("merge-base", default_remote, "HEAD", check=False).strip()
    if not base:
        return
    added = unreleased_rows(read("PATCH_NOTES.md")) - unreleased_rows(
        git("show", "%s:PATCH_NOTES.md" % base, check=False))
    if added:
        failures.append(
            "(18) PATCH_NOTES.md: this branch adds %d row(s) to Unreleased; put them in a file of "
            "%s/ named like your log entry instead (%s/README.md)" % (len(added), PATCH_NOTES_DIR, PATCH_NOTES_DIR))


def open_question_count():
    """How many rows the files of context/open-questions/ hold."""
    return sum(len(question_rows(text)) for text in open_question_files().values())


def check_union_files(failures):
    """Check 14."""
    for path in UNION_FILES:
        if os.path.exists(path):
            for problem in union_damage(read(path)):
                failures.append("(14) %s: %s" % (path, problem))


def rows_with_letters(text, letters):
    rows = set()
    for line in text.splitlines():
        match = ROW_ID.match(line)
        if match and match.group(1)[0] in letters and match.group(1)[1:].isdigit():
            rows.add(match.group(1))
    return rows


def numbered_rows_at(ref):
    """A rows and question rows on `ref` (None for the working tree).

    Questions are read from the files of context/open-questions/, from
    questions-answered.md, and from open-questions.md itself, which held the
    open rows until 2026-12-20 and still does on a branch cut before then.
    """
    def text(path):
        if ref is None:
            return read(path) if os.path.exists(path) else ""
        return git("show", "%s:%s" % (ref, path), check=False)
    rows = rows_with_letters(text(DECISIONS_FILE) or text(SPEC_FILE), "A")
    for name, content in folder_files(DECISIONS_DIR, ref).items():
        if name != "README.md":
            rows |= rows_with_letters(content, "A")
    rows |= question_rows(text(QUESTIONS_FILE)) | answered_rows(ref)
    for content in open_question_files(ref).values():
        rows |= question_rows(content)
    return rows


RELEASE_RECORD = re.compile(r"context/releases/\d+\.\d+\.\d+\.md")


def is_release_branch(name, added_files):
    """Whether a branch is a release: named `release-*`, as `release.py
    prepare` names it, or adding a release record. A session that may push
    only to its own branch makes the release there, under that branch's name."""
    return name.startswith("release-") or any(RELEASE_RECORD.fullmatch(path) for path in added_files)


def added_files(default_remote):
    base = git("merge-base", default_remote, "HEAD", check=False).strip()
    if not base:
        return set()
    return set(git("diff", "--name-only", "--diff-filter=A", base, "HEAD", check=False).split())


def current_branch():
    return branch_name(git("rev-parse", "--abbrev-ref", "HEAD", check=False).strip(), os.environ)


def is_ancestor(ref):
    """Whether the tip of `ref` is HEAD or one of its ancestors."""
    result = subprocess.run(["git", "merge-base", "--is-ancestor", ref, "HEAD"],
                            capture_output=True, text=True, check=False)
    return result.returncode == 0


def open_work(default_branch, default_remote, with_work_file=True):
    """{branch: (ref, work file text)} for unmerged remote branches.

    Only those with a work file, unless `with_work_file` is false; a branch
    that has closed its work and waits for a merge has none.
    """
    found = {}
    out = git("for-each-ref", "--format=%(refname:short)", "refs/remotes/origin",
              "--no-merged", default_remote)
    for ref in out.splitlines():
        branch = ref[len("origin/"):]
        if branch in ("HEAD", default_branch) or ref == "origin":
            continue
        shown = git("show", "%s:context/work/%s.md" % (ref, sanitize_branch(branch)), check=False)
        if shown or not with_work_file:
            found[branch] = (ref, shown)
    return found


def check_claims(default_branch, default_remote, failures, warnings):
    """Check 15. Returns a line naming the next free numbers."""
    here = current_branch()
    own_file = "context/work/%s.md" % sanitize_branch(here)
    own = parse_claims(read(own_file)) if os.path.exists(own_file) else set()
    on_main = numbered_rows_at(default_remote)
    open_branches = open_work(default_branch, default_remote, False)
    merged_here = {branch for branch, (ref, _text) in open_branches.items() if is_ancestor(ref)}
    others = {}
    for branch, (ref, text) in other_open_branches(open_branches, here, merged_here).items():
        others[branch] = parse_claims(text) | (numbered_rows_at(ref) - on_main)
    added = numbered_rows_at(None) - on_main
    if here == default_branch:
        added = set()
    # Read only for a branch that would fail: most share nothing but `main`.
    shared = {}
    for branch, theirs in others.items():
        if (own | added) & theirs:
            parted = git("merge-base", "HEAD", open_branches[branch][0], check=False).strip()
            if parted:
                shared[branch] = numbered_rows_at(parted)
    found_failures, found_warnings = claim_findings(own, without_shared(others, shared), on_main, added)
    failures.extend("(15) " + item for item in found_failures)
    warnings.extend("(15) " + item for item in found_warnings)
    every = on_main | own | added
    for claimed in others.values():
        every |= claimed
    return "Next free numbers after every claim: %s, %s" % (next_free("A", every), next_free("Q", every))


def changed_files(ref, default_remote):
    base = git("merge-base", default_remote, ref, check=False).strip()
    if not base:
        return set()
    return set(git("diff", "--name-only", base, ref, check=False).split())


def check_overlap(default_branch, default_remote, warnings):
    """Check 16."""
    here = current_branch()
    if here == default_branch:
        return
    own = changed_files("HEAD", default_remote)
    own |= set(git("diff", "--name-only", "HEAD", check=False).split())
    others = {branch: changed_files(ref, default_remote)
              for branch, (ref, _text) in open_work(default_branch, default_remote, False).items()
              if branch != here}
    warnings.extend("(16) " + item for item in overlap_findings(own, others))


def check_sim(default_branch, default_remote, warnings):
    """Check 17."""
    here = current_branch()
    if here == default_branch:
        return
    own_file = "context/work/%s.md" % sanitize_branch(here)
    own_text = read(own_file) if os.path.exists(own_file) else ""
    own = changed_files("HEAD", default_remote)
    own |= set(git("diff", "--name-only", "HEAD", check=False).split())
    others = {branch: (text, changed_files(ref, default_remote))
              for branch, (ref, text) in open_work(default_branch, default_remote, False).items()
              if branch != here}
    warnings.extend("(17) " + item for item in sim_findings((own_text, own), others))


def check_pending_rows(default_branch, default_remote, failures):
    """Check 20."""
    here = current_branch()
    base = git("merge-base", default_remote, "HEAD", check=False).strip()
    exempt = here == default_branch or is_release_branch(here, added_files(default_remote)) or not base
    is_question = lambda item: bool(QUESTION_ID.fullmatch(item))  # noqa: E731
    for gathered, folder, is_row_id in (
            (DECISIONS_FILE, DECISIONS_DIR, lambda item: bool(DECISION_ID.match(item))),
            (ANSWERED_FILE, ANSWERED_DIR, is_question)):
        now = set(row_ids(read(gathered))) if os.path.exists(gathered) else set()
        added = set()
        if not exempt:
            added = now - set(row_ids(git("show", "%s:%s" % (base, gathered), check=False)))
        for problem in pending_row_findings(gathered, folder, folder_files(folder), now, added, is_row_id):
            failures.append("(20) " + problem)


def check_merges(default_branch, default_remote, warnings):
    """Check 21."""
    here = current_branch()
    if here == default_branch:
        return
    others = {default_remote: default_remote}
    for branch, (ref, _text) in open_work(default_branch, default_remote, False).items():
        if branch != here and not is_ancestor(ref):
            others[branch] = ref
    mine = changed_files("HEAD", default_remote)
    conflicts, union_both = {}, {}
    for name, ref in others.items():
        result = subprocess.run(["git", "merge-tree", "--write-tree", "--name-only", "HEAD", ref],
                                capture_output=True, text=True, check=False)
        if result.returncode == 1:
            # Of another branch, only what this branch changed: the rest is
            # between that branch and the default branch.
            conflicts[name] = [path for path in merge_conflicts(result.stdout)
                               if name == default_remote or path in mine]
        if name == default_remote:
            base = git("merge-base", ref, "HEAD", check=False).strip()
            theirs = set(git("diff", "--name-only", base, ref, check=False).split()) if base else set()
            union_both[name] = sorted(mine & theirs & set(UNION_FILES))
    warnings.extend("(21) " + item for item in merge_findings(conflicts, union_both))


def branches_in_flight(default_branch, default_remote):
    lines = []
    out = git("for-each-ref", "--format=%(refname:short)", "refs/remotes/origin",
              "--no-merged", default_remote)
    for ref in out.splitlines():
        branch = ref[len("origin/"):]
        if branch in ("HEAD", default_branch) or ref == "origin":
            continue
        work_file = "context/work/%s.md" % sanitize_branch(branch)
        shown = git("show", "%s:%s" % (ref, work_file), check=False)
        goal = shown.splitlines()[0].lstrip("# ").strip() if shown else "(no work file)"
        claimed = sorted(parse_claims(shown), key=id_sort_key) if shown else []
        numbers = " [numbers: %s]" % ", ".join(claimed) if claimed else ""
        lines.append("  %s: %s%s" % (branch, goal, numbers))
    return lines


def main():
    os.chdir(git("rev-parse", "--show-toplevel").strip())
    failures = []
    warnings = []
    baseline = setup_fact("Baseline commit")
    default_branch = setup_fact("Default branch") or "main"
    default_remote = "origin/" + default_branch
    if not baseline:
        failures.append("(1) context/setup.md has no 'Baseline commit: `<sha>`' line")
    else:
        check_commit_order(baseline, default_remote, failures)
    check_links(failures)
    check_index(failures)
    check_ids(failures)
    check_question_rows(failures)
    check_numbered_rows(failures, "L", "context/legacy.md", "5b")
    check_names(default_remote, failures)
    check_local_default(default_branch, default_remote, failures)
    check_decisions(failures)
    check_spike_mentions(failures)
    always_read = check_word_limits(failures, warnings)
    check_status(default_remote, warnings)
    check_entry_names(failures)
    check_agent_pairs(failures)
    check_union_files(failures)
    next_numbers = check_claims(default_branch, default_remote, failures, warnings)
    check_overlap(default_branch, default_remote, warnings)
    check_sim(default_branch, default_remote, warnings)
    check_patch_notes(default_branch, default_remote, failures)
    check_open_questions(failures)
    check_pending_rows(default_branch, default_remote, failures)
    check_merges(default_branch, default_remote, warnings)

    print("Unmerged remote branches (as of the last fetch):")
    in_flight = branches_in_flight(default_branch, default_remote)
    print("\n".join(in_flight) if in_flight else "  none")
    print(next_numbers)
    print("Open questions waiting on treemom: %d" % open_question_count())
    print()
    if always_read:
        print("Read by every session (words of limit):")
        print("\n".join(always_read))
        print()
    if warnings:
        print("Warnings:")
        for warning in warnings:
            print("  " + warning)
        print()
    if failures:
        print("FAIL: %d problem(s)" % len(failures))
        for failure in failures:
            print("  " + failure)
        return 1
    print("OK: all checks passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
