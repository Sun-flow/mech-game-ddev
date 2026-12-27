#!/usr/bin/env python3
"""Release tooling (SPECS.md 13.9; context/releases/README.md).

    python3 context/release.py prepare 0.5.1 --summary "The fifth playtest build: ..."
        Makes the release pull request from the newest `main`: the version in
        Cargo.toml and Cargo.lock, the rows of patch-notes/ (and of an
        Unreleased section of PATCH_NOTES.md, if one is left) under
        "0.5.1 (date)" with their Known issues, the files of patch-notes/
        removed, the rows of SPECS-decisions/ and context/questions-answered/
        moved to the end of their tables, the version in README.md and
        release/README.txt, context/status.md, the record
        context/releases/0.5.1.md and a log entry, as two commits (the claim,
        then the release) on the branch `release-0.5.1`; pushes it and opens
        the pull request with `gh` when `gh` is signed in.
    python3 context/release.py pending
        Prints the rows the next release will list, gathered from patch-notes/.
    python3 context/release.py tag 0.5.1
        Once treemom has merged that pull request: checks that `main` holds
        0.5.1 and pushes the tag `v0.5.1` on it, which starts
        .github/workflows/release.yml.

Used by the release workflow:

    check VERSION        main-side checks: version, patch notes section, record
    notes VERSION FILE   writes the release text from PATCH_NOTES.md
    smoke ZIP VERSION    unpacks a zip, checks its files, starts the program and
                         waits for `app_started` with VERSION in its events file

Standard library only, so it runs the same on Windows and Linux.
"""

import argparse
import datetime
import json
import os
import posixpath
import re
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VERSION_RE = re.compile(r"^\d+\.\d+\.\d+$")
TYPE_ORDER = ["New", "Changed", "Fixed", "Removed"]
TABLE_HEAD = "| Type | Area | Change |\n| --- | --- | --- |"
AREAS = ["Match", "Units", "Techs", "Balance", "Online", "Controls", "Camera", "Screens", "Settings",
         "Performance", "Install", "Audio"]
FRAGMENTS = "patch-notes"
# (the table a release gathers rows into, the folder they wait in)
ROW_FOLDERS = (("SPECS-decisions.md", "SPECS-decisions"),
               ("context/questions-answered.md", "context/questions-answered"))
NUMBERED_ROW = re.compile(r"^\|\s*((?:[A-Z]{1,2}\d+)(?:\.\d+)?)\s*\|")
REPO_URL = "https://github.com/Sun-flow/mech-game-ddev"


class ReleaseError(Exception):
    pass


# ---------------------------------------------------------------- files


def path(*parts):
    return os.path.join(ROOT, *parts)


def read(rel):
    with open(path(rel), encoding="utf-8", newline="") as f:
        return f.read()


def write(rel, text):
    with open(path(rel), "w", encoding="utf-8", newline="") as f:
        f.write(text)


def replace_once(text, old, new, where):
    if text.count(old) != 1:
        raise ReleaseError("%s: expected %r once, found it %d times" % (where, old, text.count(old)))
    return text.replace(old, new)


# ---------------------------------------------------------------- pure edits


def workspace_version(cargo_toml):
    match = re.search(r"^\[workspace\.package\][^\[]*?^version = \"([^\"]+)\"", cargo_toml, re.M | re.S)
    if not match:
        raise ReleaseError("Cargo.toml: no version in [workspace.package]")
    return match.group(1)


def set_workspace_version(cargo_toml, old, new):
    pattern = re.compile(r"(^\[workspace\.package\][^\[]*?^version = \")" + re.escape(old) + "\"", re.M | re.S)
    result, count = pattern.subn(lambda m: m.group(1) + new + '"', cargo_toml)
    if count != 1:
        raise ReleaseError("Cargo.toml: could not set the version")
    return result


def set_lock_versions(cargo_lock, old, new):
    """Raises the workspace's own crates: the blocks with no `source`."""
    blocks = cargo_lock.split("\n[[package]]\n")
    changed = 0
    for i, block in enumerate(blocks):
        if i == 0 or "\nsource = " in block:
            continue
        line = 'version = "%s"' % old
        if "\n" + line + "\n" in block or block.endswith("\n" + line):
            blocks[i] = block.replace("\n" + line, '\nversion = "%s"' % new, 1)
            changed += 1
    if changed == 0:
        raise ReleaseError("Cargo.lock: no workspace crate at %s" % old)
    return "\n[[package]]\n".join(blocks), changed


def section_bounds(text, heading_re):
    match = re.search(heading_re, text, re.M)
    if not match:
        return None
    nxt = re.search(r"^## ", text[match.end():], re.M)
    end = match.end() + nxt.start() if nxt else len(text)
    return match.start(), end


def version_section(patch_notes, version):
    bounds = section_bounds(patch_notes, r"^## " + re.escape(version) + r" \(\d{4}-\d{2}-\d{2}\)\s*$")
    if not bounds:
        raise ReleaseError("PATCH_NOTES.md has no section '## %s (YYYY-MM-DD)'" % version)
    return patch_notes[bounds[0]:bounds[1]].rstrip() + "\n"


def table_rows(text, header_start):
    """The data rows of each table in `text` whose header row starts `header_start`."""
    rows = []
    inside = False
    for line in text.replace("\r\n", "\n").splitlines():
        if not line.startswith("|"):
            inside = False
            continue
        if line.startswith("| ---"):
            continue
        if line.startswith("| ") and not inside and line.split("|")[1].strip() in ("Type", "Area"):
            inside = line.startswith(header_start)
            continue
        if inside:
            rows.append(line.rstrip())
    return rows


def check_change_row(row, where):
    cells = [cell.strip() for cell in row.strip().strip("|").split("|")]
    if len(cells) != 3 or not all(cells):
        raise ReleaseError("%s: row %r does not have three filled cells" % (where, row))
    if cells[0] not in TYPE_ORDER:
        raise ReleaseError("%s: row type %r is not one of %s" % (where, cells[0], TYPE_ORDER))
    if cells[1] not in AREAS:
        raise ReleaseError("%s: area %r is not one of %s" % (where, cells[1], AREAS))
    return TYPE_ORDER.index(cells[0])


def read_fragments(texts):
    """Changes and known issues from the files of patch-notes/.

    `texts` is a list of (name, text), in name order; returns (changes, issues).
    """
    changes, issues = [], []
    for name, text in texts:
        found = table_rows(text, "| Type ")
        for row in found:
            check_change_row(row, "%s/%s" % (FRAGMENTS, name))
        changes += found
        issues += table_rows(text, "| Area | Issue ")
    return changes, issues


def roll_patch_notes(patch_notes, old, new, date, summary, fragments=()):
    """Writes the section `## NEW (DATE)` from the rows of patch-notes/ and of
    an Unreleased section, if one is left; returns the new text.

    `fragments` is a list of (file name, text), in name order.
    """
    nl = "\r\n" if "\r\n" in patch_notes else "\n"
    text = patch_notes.replace("\r\n", "\n")
    if re.search(r"^## " + re.escape(new) + r" ", text, re.M):
        raise ReleaseError("PATCH_NOTES.md already has a section for %s" % new)
    bounds = section_bounds(text, r"^## Unreleased\s*$")
    if bounds:
        body = text[bounds[0]:bounds[1]]
    else:
        first = re.search(r"^## ", text, re.M)
        at = first.start() if first else len(text)
        bounds, body = (at, at), ""
    main_part, _, issues_part = body.partition("\n### Known issues")
    rows = table_rows(main_part, "| Type ")
    for row in rows:
        check_change_row(row, "PATCH_NOTES.md, Unreleased")
    more_rows, more_issues = read_fragments(list(fragments))
    rows += more_rows
    if not rows:
        raise ReleaseError("no rows to release: patch-notes/ holds no change and PATCH_NOTES.md no Unreleased row")

    rows.sort(key=lambda row: TYPE_ORDER.index(row.strip("|").split("|")[0].strip()))  # stable
    rows = without_repeats([row.replace("the new version", new) for row in rows])

    if issues_part.strip():
        issues = "### Known issues" + issues_part.rstrip()
        if more_issues:
            issues += "\n" + "\n".join(more_issues)
        issues = issues.replace("this version", new)
    else:
        issues = "\n".join([
            "### Known issues",
            "",
            "The known issues of %s still apply. Also:" % old,
            "",
            "| Area | Issue | Workaround |",
            "| --- | --- | --- |",
            "| Online | A %s player and a %s player cannot play each other. | Both download %s. |" % (old, new, new),
            "| Screens | Replays saved by %s are listed but cannot be watched. | None. |" % old,
            *[row.replace("this version", new) for row in more_issues],
        ])

    intro = "Every player in a match needs %s." % new
    if summary:
        intro = summary.strip() + " " + intro
    section = "\n".join([
        "## %s (%s)" % (new, date), "", intro, "", TABLE_HEAD, *rows, "", issues, "", "",
    ])
    result = text[:bounds[0]] + section + text[bounds[1]:]
    return result.replace("\n", nl)


def without_repeats(rows):
    """`rows` without a row that an earlier one already says word for word:
    two pieces of work can each write "Every player in a match needs the new
    version.", and check 14 fails on a row written twice."""
    seen, kept = set(), []
    for row in rows:
        key = " ".join(row.split())
        if key not in seen:
            seen.add(key)
            kept.append(row)
    return kept


ROW_LINK = re.compile(r"(\]\()([^)\s]+)")


def gathered_links(text, where, names, folder=FRAGMENTS, table="PATCH_NOTES.md"):
    """`text`, the file at `where`, with each link to a file of `folder` that
    the release gathered (`names`) pointing to `table` instead: a log entry
    links to its patch notes file, which the release removes. Paths are from
    the root."""
    def moved(match):
        target = match.group(2)
        if re.match(r"[a-z][a-z0-9+.-]*:|#|/", target, re.I):
            return match.group(0)
        to = posixpath.normpath(posixpath.join(posixpath.dirname(where), target))
        if posixpath.dirname(to) != folder or posixpath.basename(to) not in names:
            return match.group(0)
        return match.group(1) + posixpath.relpath(table, posixpath.dirname(where) or ".")
    return ROW_LINK.sub(moved, text)


def moved_links(row, folder, where):
    """`row` with each relative link, written for a file of `folder`, made
    relative to the file `where` instead; both are paths from the root."""
    def moved(match):
        target = match.group(2)
        if re.match(r"[a-z][a-z0-9+.-]*:|#|/", target, re.I):
            return match.group(0)
        to = posixpath.normpath(posixpath.join(folder, target))
        return match.group(1) + posixpath.relpath(to, posixpath.dirname(where) or ".")
    return ROW_LINK.sub(moved, row)


def gather_rows(table, fragments, where, folder=None):
    """Moves the numbered rows of `fragments` to the end of `table`, which
    ends with its table; returns (the new text, how many rows moved).

    `fragments` is a list of (file name, text), in name order; the rows keep
    that order, and their order in each file. A number the table or an
    earlier file already holds is an error: nothing may be written twice.
    `where` is the table's path from the root and `folder` the fragments':
    a row's relative links are rewritten to hold from the table's place.
    """
    nl = "\r\n" if "\r\n" in table else "\n"
    text = table.replace("\r\n", "\n")
    held = {match.group(1) for match in map(NUMBERED_ROW.match, text.splitlines()) if match}
    rows = []
    for name, fragment in fragments:
        for line in fragment.replace("\r\n", "\n").splitlines():
            match = NUMBERED_ROW.match(line)
            if not match:
                continue
            if match.group(1) in held:
                raise ReleaseError("%s/%s: row %s is already in the table or in an earlier file"
                                   % (where, name, match.group(1)))
            held.add(match.group(1))
            rows.append(moved_links(line.rstrip(), folder, where) if folder else line.rstrip())
    if not rows:
        return table, 0
    if not text.rstrip().splitlines()[-1].startswith("|"):
        raise ReleaseError("%s does not end with its table, so rows cannot be added at its end" % where)
    return (text.rstrip("\n") + "\n" + "\n".join(rows) + "\n").replace("\n", nl), len(rows)


def pending_table(patch_notes, fragments):
    """What the next release would list, for `release.py pending`."""
    bounds = section_bounds(patch_notes.replace("\r\n", "\n"), r"^## Unreleased\s*$")
    body = patch_notes.replace("\r\n", "\n")[bounds[0]:bounds[1]] if bounds else ""
    rows = table_rows(body.partition("\n### Known issues")[0], "| Type ")
    more_rows, issues = read_fragments(list(fragments))
    rows += more_rows
    rows.sort(key=lambda row: check_change_row(row, "pending"))
    out = [TABLE_HEAD, *rows]
    if issues:
        out += ["", "| Area | Issue | Workaround |", "| --- | --- | --- |", *issues]
    return "\n".join(out) + "\n"


def readme_txt_title(readme_txt, old, new):
    lines = readme_txt.split("\n")
    title = "Mech Game Dev %s" % old
    if not lines or lines[0].rstrip("\r") != title:
        raise ReleaseError("release/README.txt: first line is not %r" % title)
    end = "\r" if lines[0].endswith("\r") else ""
    lines[0] = "Mech Game Dev %s%s" % (new, end)
    lines[1] = "=" * len("Mech Game Dev %s" % new) + end
    return "\n".join(lines)


def known_problems(record):
    """The rows of the last table of a release record (its known problems)."""
    tables = re.split(r"\n\s*\n", record.strip())
    last = tables[-1].splitlines()
    if not last or not last[0].startswith("| Known problem"):
        raise ReleaseError("the previous record's last table is not its known problems")
    return last[2:]


def release_record(new, date, old_record, final_review):
    rows = "\n".join(known_problems(old_record))
    return """# {v}

| Field | Value |
| --- | --- |
| Version | {v} |
| Commit | the merge commit of the release pull request on `main`, tagged `v{v}`; the release workflow builds only that commit |
| Date | {d} |
| Patch notes | PATCH_NOTES.md, section "{v} ({d})" |

| Platform | Built by | Zip | SHA-256 | Signed |
| --- | --- | --- | --- | --- |
| Windows | CI | mech-game-{v}-windows-x86_64.zip | in `SHA256SUMS.txt` of the release | no |
| Linux | CI | mech-game-{v}-linux-x86_64.zip | in `SHA256SUMS.txt` of the release | no |

| Check | Result | Where recorded |
| --- | --- | --- |
| Test gate | pass | CI on the push to `main` of the tagged commit; the release workflow publishes nothing until it passes |
| CI | pass | the release pull request |
| Final review | {fr} |
| Zip starts | pass | the release workflow's run for `v{v}`: each zip unpacked and started until `app_started` {v}; it publishes nothing otherwise |
| Two-machine match | not run | |

| Known problem | Platform | Since | Tracked in |
| --- | --- | --- | --- |
{rows}
""".format(v=new, d=date, fr=final_review, rows=rows)


def status_update(status, old, new, date):
    row_re = re.compile(r"^\| " + re.escape(old) + r" \|.*$", re.M)
    if len(row_re.findall(status)) != 1:
        raise ReleaseError("context/status.md: no single Current release row for %s" % old)
    row = (
        "| {v} | tagged `v{v}` ([record](releases/{v}.md)) "
        "| Windows, Linux zips on [GitHub Releases]({u}/releases/tag/v{v}) "
        "| once published ({d}) |"
    ).format(v=new, u=REPO_URL, d=date)
    status = row_re.sub(lambda _m: row, status)
    status, count = re.subn(r"0\.2\.0 to " + re.escape(old) + r" go", "0.2.0 to %s go" % new, status)
    return status


def release_notes(patch_notes, version):
    section = version_section(patch_notes.replace("\r\n", "\n"), version)
    body = section.split("\n", 1)[1].strip("\n")
    return (
        body
        + "\n\n## Download\n\n"
        + "| Zip | System |\n| --- | --- |\n"
        + "| `mech-game-{v}-windows-x86_64.zip` | Windows 10 or 11, 64-bit; not signed |\n"
        + "| `mech-game-{v}-linux-x86_64.zip` | Linux x86-64 with glibc 2.39 or newer, X11 or Wayland |\n\n"
        + "Unzip anywhere and start `mech-game.exe` or `./mech-game`; how to host and join is in the "
        + "[README]({u}/blob/main/README.md). `SHA256SUMS.txt` holds the zips' SHA-256.\n"
    ).format(v=version, u=REPO_URL)


# ---------------------------------------------------------------- git


def git(*args, capture=True):
    result = subprocess.run(["git", *args], cwd=ROOT, capture_output=capture, text=True)
    if result.returncode != 0:
        raise ReleaseError("git %s failed: %s" % (" ".join(args), (result.stderr or "").strip()))
    return (result.stdout or "").strip()


def owner_repo():
    url = git("remote", "get-url", "origin")
    match = re.search(r"github\.com[:/]([^/]+)/([^/.]+?)(?:\.git)?/?$", url)
    if not match:
        raise ReleaseError("origin is not a GitHub repository: %s" % url)
    return match.group(1), match.group(2)


def commit(message):
    git("commit", "-q", "-m", message)


def check_version(version):
    if not VERSION_RE.match(version):
        raise ReleaseError("version %r is not X.Y.Z" % version)


# ---------------------------------------------------------------- commands


def relink_notes(names, folder, table):
    """Point every note of `context/` that links to a gathered file of
    `folder` (`names`) to `table` instead, as the release removes the file."""
    for top, _dirs, files in os.walk(path("context")):
        for name in sorted(files):
            if not name.endswith(".md"):
                continue
            rel = posixpath.join(*os.path.relpath(os.path.join(top, name), ROOT).split(os.sep))
            text = read(rel)
            moved = gathered_links(text, rel, names, folder, table)
            if moved != text:
                write(rel, moved)


def cmd_prepare(args):
    new = args.version
    check_version(new)
    if git("status", "--porcelain"):
        raise ReleaseError("the checkout has uncommitted changes; commit or stash them first")
    date = args.date or datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")
    branch = args.branch or "release-" + new
    git("fetch", "-q", "origin", "main")
    git("checkout", "-q", "-B", branch, "FETCH_HEAD")

    old = workspace_version(read("Cargo.toml"))
    if old == new:
        raise ReleaseError("main is already at %s" % new)
    if os.path.exists(path("context", "releases", new + ".md")):
        raise ReleaseError("context/releases/%s.md exists already" % new)

    stem = re.sub(r"[^A-Za-z0-9._-]", "-", branch)
    work_rel = "context/work/%s.md" % stem
    write(work_rel, (
        "# Release {v}\n\n"
        "- Branch: `{b}`. PR: opened by `context/release.py prepare`.\n"
        "- State: claimed by `context/release.py prepare`.\n"
        "- Next action: the release commit, made by the same run.\n"
        "- Sim: no\n- Numbers: none\n- Tried and ruled out: nothing.\n"
        "- Waiting on treemom: nothing.\n- Last verified: none yet ({d}).\n"
    ).format(v=new, b=branch, d=date))
    git("add", work_rel)
    commit("Claim: release %s (work file)" % new)

    write("Cargo.toml", set_workspace_version(read("Cargo.toml"), old, new))
    lock, crates = set_lock_versions(read("Cargo.lock"), old, new)
    write("Cargo.lock", lock)
    fragments = fragment_files()
    write("PATCH_NOTES.md", roll_patch_notes(read("PATCH_NOTES.md"), old, new, date, args.summary,
                                             [(name, read(rel)) for name, rel in fragments]))
    for _name, rel in fragments:
        git("rm", "-q", rel)
    names = {name for name, _rel in fragments}
    for name in sorted(os.listdir(path("context", "log"))):
        log_entry = "context/log/" + name
        if name.endswith(".md"):
            text = read(log_entry)
            moved = gathered_links(text, log_entry, names)
            if moved != text:
                write(log_entry, moved)
    gathered = []
    for table_rel, folder in ROW_FOLDERS:
        waiting = fragment_files(folder)
        text, moved = gather_rows(read(table_rel), [(name, read(rel)) for name, rel in waiting], table_rel, folder)
        write(table_rel, text)
        for _name, rel in waiting:
            git("rm", "-q", rel)
        relink_notes({name for name, _rel in waiting}, folder, table_rel)
        gathered.append("%d row(s) of `%s/` moved into `%s`" % (moved, folder, table_rel))
    readme = read("README.md")
    readme = replace_once(readme, "version %s." % old, "version %s." % new, "README.md")
    for system in ("windows", "linux"):
        name = "mech-game-%s-" + system + "-x86_64.zip"
        readme = replace_once(readme, name % old, name % new, "README.md")
    write("README.md", readme)
    write("release/README.txt", readme_txt_title(read("release/README.txt"), old, new))
    write("context/status.md", status_update(read("context/status.md"), old, new, date))
    final_review = args.final_review or "not run | none named when the release was prepared"
    write("context/releases/%s.md" % new,
          release_record(new, date, read("context/releases/%s.md" % old), final_review))
    now = datetime.datetime.now(datetime.timezone.utc)
    log_rel = "context/log/%s-release-%s.md" % (now.strftime("%Y-%m-%d-%H%M"), new.replace(".", "-"))
    write(log_rel, (
        "# Release {v}: version, patch notes, record\n\n"
        "- Date and who: {d}, `context/release.py prepare`, run for treemom.\n"
        "- PR and branch: the release pull request, `{b}`.\n"
        "- Input: treemom chose to release {v}.\n"
        "- Changed: the `game` version and the {n} workspace crates {o} to {v} (`Cargo.toml`, `Cargo.lock`); "
        "the rows of `patch-notes/` (its files removed) under \"{v} ({d})\" of `PATCH_NOTES.md` with their "
        "Known issues; {g} (their files removed); the version in "
        "`README.md` and `release/README.txt`; `context/status.md`; the record `context/releases/{v}.md`.\n"
        "- Player-facing: the {v} section of `PATCH_NOTES.md`.\n"
        "- Compatibility: {v} does not play {o} (the version check, `SPECS.md` R7.6); replays of {o} are "
        "listed but cannot be watched.\n"
        "- Verified: CI on this pull request; the release workflow builds, starts and publishes the zips "
        "after the tag `v{v}` is pushed.\n"
        "- Open: after the merge, `python3 context/release.py tag {v}`.\n"
    ).format(v=new, o=old, d=date, b=branch, n=crates, g=" and ".join(gathered)))
    git("rm", "-q", work_rel)
    git("add", "-A", "Cargo.toml", "Cargo.lock", "PATCH_NOTES.md", "README.md", "release/README.txt",
        *[table_rel for table_rel, _folder in ROW_FOLDERS],
        "context")
    commit("Release %s: version, patch notes, status, record, log entry" % new)
    print("Made %s with the release commit of %s (%s to %s)." % (branch, new, old, new))

    check = subprocess.run([sys.executable, path("context", "check.py")], cwd=ROOT)
    if check.returncode != 0:
        raise ReleaseError("context/check.py failed; the branch is not pushed")
    if args.no_push:
        print("Not pushed (--no-push). Push it with: git push -u origin %s" % branch)
        return
    git("push", "-q", "-u", "origin", branch, capture=False)
    open_pull_request(new, old, date, branch)


def open_pull_request(new, old, date, branch):
    owner, repo = owner_repo()
    body = (
        "Release %s: the version (%s to %s), the patch notes section \"%s (%s)\", the record "
        "`context/releases/%s.md` and `context/status.md`, made by `context/release.py prepare`.\n\n"
        "After merging: `python3 context/release.py tag %s` pushes the tag `v%s`, and the release "
        "workflow builds, starts and publishes both zips.\n"
    ) % (new, old, new, new, date, new, new, new)
    if shutil.which("gh") is None:
        print("gh is not installed: open the pull request at https://github.com/%s/%s/pull/new/%s" % (owner, repo, branch))
        return
    result = subprocess.run(
        ["gh", "api", "repos/%s/%s/pulls" % (owner, repo), "-f", "title=Release %s" % new,
         "-f", "head=%s" % branch, "-f", "base=main", "-f", "body=%s" % body, "--jq", ".html_url"],
        cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        print("Could not open the pull request (%s); open it at https://github.com/%s/%s/pull/new/%s"
              % (result.stderr.strip(), owner, repo, branch))
        return
    print("Pull request: %s" % result.stdout.strip())


def fragment_files(rel=FRAGMENTS):
    """[(name, path relative to the root)] of the files in a folder of rows
    that wait for a release (patch-notes/ unless named), by name."""
    folder = path(*rel.split("/"))
    if not os.path.isdir(folder):
        return []
    return [(name, "%s/%s" % (rel, name)) for name in sorted(os.listdir(folder))
            if name.endswith(".md") and name != "README.md"]


def cmd_pending(_args):
    fragments = fragment_files()
    print(pending_table(read("PATCH_NOTES.md"), [(name, read(rel)) for name, rel in fragments]), end="")
    print("(%d file(s) in %s/)" % (len(fragments), FRAGMENTS), file=sys.stderr)


def cmd_tag(args):
    version = args.version
    check_version(version)
    tag = "v" + version
    git("fetch", "-q", "origin", "main")
    sha = git("rev-parse", "FETCH_HEAD")
    errors = main_side_errors(version, git("show", "FETCH_HEAD:Cargo.toml"),
                              git("show", "FETCH_HEAD:PATCH_NOTES.md"),
                              exists_at("FETCH_HEAD", "context/releases/%s.md" % version))
    if errors:
        raise ReleaseError("main is not ready for %s:\n  %s" % (tag, "\n  ".join(errors)))
    if git("ls-remote", "--tags", "origin", "refs/tags/" + tag):
        raise ReleaseError("the tag %s exists on GitHub already" % tag)
    git("tag", tag, sha)
    git("push", "-q", "origin", "refs/tags/" + tag, capture=False)
    owner, repo = owner_repo()
    print("Pushed %s on %s. The release workflow runs at https://github.com/%s/%s/actions/workflows/release.yml"
          % (tag, sha[:9], owner, repo))


def exists_at(ref, rel):
    return subprocess.run(["git", "cat-file", "-e", "%s:%s" % (ref, rel)], cwd=ROOT,
                          capture_output=True).returncode == 0


def main_side_errors(version, cargo_toml, patch_notes, has_record):
    errors = []
    found = workspace_version(cargo_toml)
    if found != version:
        errors.append("the game version in Cargo.toml is %s, not %s" % (found, version))
    try:
        version_section(patch_notes.replace("\r\n", "\n"), version)
    except ReleaseError as error:
        errors.append(str(error))
    if not has_record:
        errors.append("context/releases/%s.md does not exist" % version)
    return errors


def cmd_check(args):
    check_version(args.version)
    errors = main_side_errors(args.version, read("Cargo.toml"), read("PATCH_NOTES.md"),
                              os.path.exists(path("context", "releases", args.version + ".md")))
    if errors:
        raise ReleaseError("not ready for v%s:\n  %s" % (args.version, "\n  ".join(errors)))
    print("Ready for v%s." % args.version)


def cmd_notes(args):
    with open(args.out, "w", encoding="utf-8", newline="\n") as f:
        f.write(release_notes(read("PATCH_NOTES.md"), args.version))
    print("Wrote the release text to %s." % args.out)


def cmd_smoke(args):
    version = args.version
    program = "mech-game.exe" if os.name == "nt" else "mech-game"
    with zipfile.ZipFile(args.zip) as archive:
        names = sorted(archive.namelist())
        if names != sorted([program, "README.txt"]):
            raise ReleaseError("the zip holds %s, not %s and README.txt" % (names, program))
        work = tempfile.mkdtemp(prefix="mech-game-smoke-")
        archive.extractall(work)
    readme = open(os.path.join(work, "README.txt"), encoding="utf-8").readline().strip()
    if readme != "Mech Game Dev %s" % version:
        raise ReleaseError("README.txt starts %r, not 'Mech Game Dev %s'" % (readme, version))
    exe = os.path.join(work, program)
    if os.name != "nt":
        os.chmod(exe, 0o755)
    usage = subprocess.run([exe, "--no-such-option"], capture_output=True, text=True, timeout=60)
    if usage.returncode != 2 or "Usage: mech-game" not in usage.stdout:
        raise ReleaseError("an unknown option gave status %d and %r" % (usage.returncode, usage.stdout[:200]))
    logs = os.path.join(work, "logs")
    env = dict(os.environ)
    if os.name != "nt":
        env["HOME"] = os.path.join(work, "home")
        env["XDG_CONFIG_HOME"] = os.path.join(work, "home", ".config")
        env["XDG_DATA_HOME"] = os.path.join(work, "home", ".local", "share")
    started = None
    process = subprocess.Popen([exe, "--log-dir", logs, "--instance", "smoke"], env=env,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        deadline = time.monotonic() + args.timeout
        while started is None and time.monotonic() < deadline:
            time.sleep(1)
            started = find_app_started(logs)
            if process.poll() is not None:
                time.sleep(1)
                started = started or find_app_started(logs)
                break
    finally:
        if process.poll() is None:
            process.kill()
            process.wait(timeout=30)
    if started is None:
        raise ReleaseError("no app_started in %s within %d s (exit status %s)"
                           % (logs, args.timeout, process.returncode))
    if started.get("version") != version:
        raise ReleaseError("app_started says version %r, not %s" % (started.get("version"), version))
    print("Zip starts: %s holds %s and README.txt; app_started %s on %s."
          % (os.path.basename(args.zip), program, started["version"], started.get("os")))


def find_app_started(logs):
    for folder, _dirs, files in os.walk(logs):
        for name in files:
            if name.startswith("events-") and name.endswith(".jsonl"):
                with open(os.path.join(folder, name), encoding="utf-8") as f:
                    for line in f:
                        try:
                            event = json.loads(line)
                        except ValueError:
                            continue
                        if event.get("ev") == "app_started":
                            return event
    return None


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("prepare", help="make the release pull request")
    p.add_argument("version")
    p.add_argument("--summary", help="the sentence that opens the version's patch notes")
    p.add_argument("--date", help="the release date, YYYY-MM-DD (default: today, UTC)")
    p.add_argument("--branch", help="the branch (default: release-VERSION)")
    p.add_argument("--final-review", help="the record's Final review cells: 'RESULT | WHERE'")
    p.add_argument("--no-push", action="store_true", help="make the commits but do not push")
    p.set_defaults(func=cmd_prepare)
    p = sub.add_parser("pending", help="print the rows the next release will list")
    p.set_defaults(func=cmd_pending)
    p = sub.add_parser("tag", help="push the tag vVERSION on main")
    p.add_argument("version")
    p.set_defaults(func=cmd_tag)
    p = sub.add_parser("check", help="check that this checkout is ready for vVERSION")
    p.add_argument("version")
    p.set_defaults(func=cmd_check)
    p = sub.add_parser("notes", help="write the release text")
    p.add_argument("version")
    p.add_argument("out")
    p.set_defaults(func=cmd_notes)
    p = sub.add_parser("smoke", help="unpack a zip and start the program")
    p.add_argument("zip")
    p.add_argument("version")
    p.add_argument("--timeout", type=int, default=90)
    p.set_defaults(func=cmd_smoke)
    args = parser.parse_args(argv)
    try:
        args.func(args)
    except ReleaseError as error:
        print("release.py: %s" % error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
