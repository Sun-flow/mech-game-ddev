#!/usr/bin/env python3
"""Fetch the files the upload service has stored (SPECS.md R18.17, R22.10).

    python3 server/fetch.py --since YYYY-MM-DD --out FOLDER
    python3 server/fetch.py --matches --since YYYY-MM-DD --out FOLDER

Lists the index rows received on or after that UTC date, prints them as a
table, and writes each row's object to FOLDER, unpacked when the game sent
it packed (R18.15), skipping files that are already there.

Without `--matches` the rows are the feedback files, written as ID.json;
`mech-harness feedback FOLDER/ID.json DIR` then reads one. With it they are
the match files players shared (section 22), written as ID.mgm;
`mech-harness verify FOLDER/ID.mgm` then replays one. Several players send
the same match, and anyone can post to a public address: the table shows
each row's match ID, and only a file that `verify` passes is a true match.

It holds no token: it runs Wrangler (`npx wrangler`, from this folder), which
must be logged in to the account that owns the service (`npx wrangler login`).
Python's standard library only.
"""

from __future__ import annotations

import argparse
import collections
import datetime
import gzip
import json
import os
import re
import shutil
import subprocess
import sys
import zlib

NAME = "mech-game-uploads"  # the bucket and the database, as in wrangler.toml
SERVER_DIR = os.path.dirname(os.path.abspath(__file__))

# The first two bytes of a packed file; no JSON text starts with them.
PACKED = b"\x1f\x8b"

# The most a packed file may unpack to. The service checks only its start, so
# what follows is whatever a sender made it.
UNPACKED_LIMIT = 256 * 1024 * 1024
CHUNK = 1024 * 1024

# The most a match file holds: its 12 header bytes and a payload of 16 MiB
# (SPECS.md section 13.3, R22.10).
MATCH_LIMIT = 12 + 16 * 1024 * 1024

DATE = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")
ID = re.compile(r"[0-9a-f]{16}")
RECEIVED = re.compile(r"([0-9]{4})-([0-9]{2})-([0-9]{2})T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]{1,6})?Z")

RATINGS = ("balance", "feel", "interface", "look", "performance", "fun")
COLUMNS = (
    ("received", "id", "game_version", "form", "kind", "screen")
    + tuple("rating_" + name for name in RATINGS)
    + ("size",)
)
# The table's headings, one for each column.
HEADINGS = ("received", "id", "version", "form", "kind", "screen", "bal", "feel", "int", "look", "perf", "fun", "bytes")

# One kind of stored file: its index table, which is also the first part of
# its objects' keys under `prefix`, the ending of its objects and files, the
# index's columns with the table's heading for each, the most one may unpack
# to, and what the script calls it.
Kind = collections.namedtuple("Kind", "table prefix ending columns headings limit name")

FEEDBACK = Kind("feedback", "feedback", ".json", COLUMNS, HEADINGS, UNPACKED_LIMIT, "feedback files")
MATCHES = Kind(
    "matches",
    "match",
    ".mgm",
    ("received", "id", "game_version", "protocol", "match_id", "layout", "size"),
    ("received", "id", "version", "protocol", "match", "layout", "bytes"),
    MATCH_LIMIT,
    "match files",
)


class Refused(Exception):
    """An argument, an index row or Wrangler's output is not as expected."""


def check_date(text: str) -> str:
    """The date as given, when it is a real date written YYYY-MM-DD.

    The date goes into the text of an SQL command, because Wrangler's command
    line takes no bound parameters, so nothing but ten digits and hyphens
    passes.
    """
    if not isinstance(text, str) or DATE.fullmatch(text) is None:
        raise Refused("the date must be written YYYY-MM-DD")
    try:
        datetime.date.fromisoformat(text)
    except ValueError:
        raise Refused("no such date: " + text) from None
    return text


def select_sql(since: str, kind: Kind = FEEDBACK) -> str:
    """The query for the index rows received on or after `since` (UTC)."""
    return (
        "SELECT " + ", ".join(kind.columns) + " FROM " + kind.table + " "
        "WHERE received >= '" + check_date(since) + "' ORDER BY received, id"
    )


def list_command(since: str, kind: Kind = FEEDBACK) -> list[str]:
    """Wrangler's arguments, after `npx`, that print the rows as JSON."""
    return ["wrangler", "d1", "execute", NAME, "--remote", "--json", "--command", select_sql(since, kind)]


def parse_rows(output: str) -> list[dict]:
    """The rows in what `wrangler d1 execute --json` printed.

    The output is a list with one object for each statement, each holding its
    rows under `results`.
    """
    try:
        data = json.loads(output)
    except ValueError:
        raise Refused("Wrangler's output is not JSON") from None
    if isinstance(data, dict):
        data = [data]
    if not isinstance(data, list) or len(data) != 1 or not isinstance(data[0], dict):
        raise Refused("Wrangler's output is not one result")
    if data[0].get("success") is False:
        raise Refused("the query did not succeed")
    rows = data[0].get("results")
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        raise Refused("Wrangler's output holds no list of rows")
    return rows


def object_key(row: dict, kind: Kind = FEEDBACK) -> str:
    """The key of a row's object: feedback/YYYY/MM/DD/ID.json, or
    match/YYYY/MM/DD/ID.mgm for a match file.

    The row comes from the index and is checked before a path is built from
    it: `id` is 16 hexadecimal digits and `received` starts with a date.
    """
    ident = row.get("id")
    received = row.get("received")
    if not isinstance(ident, str) or ID.fullmatch(ident) is None:
        raise Refused("a row's id is not 16 hexadecimal digits")
    match = RECEIVED.fullmatch(received) if isinstance(received, str) else None
    if match is None:
        raise Refused("row " + ident + ": received is not a UTC time")
    year, month, day = match.group(1, 2, 3)
    check_date(year + "-" + month + "-" + day)
    return kind.prefix + "/" + year + "/" + month + "/" + day + "/" + ident + kind.ending


def file_name(row: dict, kind: Kind = FEEDBACK) -> str:
    """The name a row's object is written under: ID.json, or ID.mgm."""
    object_key(row, kind)
    return row["id"] + kind.ending


def get_command(row: dict, path: str, kind: Kind = FEEDBACK) -> list[str]:
    """Wrangler's arguments, after `npx`, that write a row's object to `path`."""
    return ["wrangler", "r2", "object", "get", NAME + "/" + object_key(row, kind), "--remote", "--file", path]


def unpack(source: str, target: str, limit: int = UNPACKED_LIMIT) -> None:
    """Write the file at `source` to `target`, unpacked when it is packed."""
    with open(source, "rb") as sent:
        packed = sent.read(len(PACKED)) == PACKED
    if not packed:
        shutil.copyfile(source, target)
        return
    size = 0
    try:
        with gzip.open(source, "rb") as sent, open(target, "wb") as out:
            while chunk := sent.read(CHUNK):
                size += len(chunk)
                if size > limit:
                    raise Refused("unpacks to more than " + str(limit) + " bytes")
                out.write(chunk)
    except (EOFError, zlib.error, gzip.BadGzipFile):
        raise Refused("does not unpack") from None


def cell(value: object) -> str:
    """One value of the table: `-` for none, and no control characters.

    `form`, `kind` and `screen`, and a match file's version, are whatever a
    sender wrote, so a character that could move the cursor or change the
    terminal is shown as `?`.
    """
    if value is None:
        return "-"
    if isinstance(value, bool) or not isinstance(value, (str, int)):
        return "?"
    text = str(value)
    return "".join(ch if ch.isprintable() and ch != "|" else "?" for ch in text)[:40]


def table(rows: list[dict], kind: Kind = FEEDBACK) -> str:
    """The rows as a text table, one line each under a heading line."""
    lines = [list(kind.headings)] + [[cell(row.get(column)) for column in kind.columns] for row in rows]
    widths = [max(len(line[i]) for line in lines) for i in range(len(kind.headings))]
    return "\n".join("  ".join(text.ljust(width) for text, width in zip(line, widths)).rstrip() for line in lines)


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="List the feedback files, or with --matches the shared match files, "
        "received on or after a date and write each to a folder."
    )
    parser.add_argument(
        "--matches", action="store_true", help="fetch the match files players shared, not the feedback files"
    )
    parser.add_argument("--since", required=True, metavar="YYYY-MM-DD", help="the first UTC date to fetch")
    parser.add_argument(
        "--out", required=True, metavar="FOLDER", help="where the files are written, as ID.json or ID.mgm"
    )
    args = parser.parse_args(argv)
    try:
        check_date(args.since)
    except Refused as refused:
        parser.error(str(refused))
    return args


def npx_command(npx: str, arguments: list[str]) -> list[str]:
    """The whole command: `--yes` lets `npx` fetch Wrangler without asking.

    Without it `npx` asks before it installs a package, and the question is
    not seen here, so the script would wait for an answer for ever.
    """
    return [npx, "--yes"] + arguments


def wrangler(arguments: list[str], capture: bool) -> str:
    """Run `npx --yes ARGUMENTS` from this folder; its standard output when captured."""
    npx = shutil.which("npx")
    if npx is None:
        raise Refused("npx was not found: install Node.js")
    done = subprocess.run(
        npx_command(npx, arguments),
        cwd=SERVER_DIR,
        stdout=subprocess.PIPE if capture else subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
    if done.returncode != 0:
        detail = (done.stderr or "").strip() or (done.stdout or "").strip()
        raise Refused("wrangler " + " ".join(arguments[1:4]) + " failed:\n" + detail)
    return done.stdout or ""


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    kind = MATCHES if args.matches else FEEDBACK
    out = os.path.abspath(args.out)
    try:
        rows = parse_rows(wrangler(list_command(args.since, kind), capture=True))
    except Refused as refused:
        print("fetch.py: " + str(refused), file=sys.stderr)
        return 1

    print(table(rows, kind))
    os.makedirs(out, exist_ok=True)
    written = skipped = failed = 0
    for row in rows:
        try:
            path = os.path.join(out, file_name(row, kind))
            if os.path.exists(path):
                skipped += 1
                continue
            # Written under other names first, so that a download cut short or
            # a file that does not unpack is not taken for one already fetched.
            part, sent = path + ".part", path + ".sent"
            wrangler(get_command(row, sent, kind), capture=False)
            try:
                unpack(sent, part, kind.limit)
            except Refused as refused:
                if os.path.exists(part):
                    os.remove(part)
                raise Refused("row " + row["id"] + ": " + str(refused)) from None
            finally:
                os.remove(sent)
            os.replace(part, path)
            written += 1
        except (Refused, OSError) as refused:
            failed += 1
            print("fetch.py: " + str(refused), file=sys.stderr)
    print(
        f"{len(rows)} {kind.name}: {written} written, {skipped} already there, {failed} failed; folder {args.out}"
    )
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
