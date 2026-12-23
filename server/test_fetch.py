"""Tests for the pure functions of fetch.py.

    python3 -m unittest discover -s server -p "test_*.py"
"""

import contextlib
import gzip
import io
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import fetch  # noqa: E402


def row(**changes):
    values = {
        "received": "2026-12-22T10:20:30.123Z",
        "id": "0123456789abcdef",
        "game_version": "0.7.0",
        "form": "experience",
        "kind": "EXP",
        "screen": "build",
        "rating_balance": 3,
        "rating_feel": None,
        "rating_interface": 4,
        "rating_look": None,
        "rating_performance": 5,
        "rating_fun": 1,
        "size": 1234,
    }
    values.update(changes)
    return values


class CheckDate(unittest.TestCase):
    def test_a_date_passes(self):
        self.assertEqual(fetch.check_date("2026-12-22"), "2026-12-22")
        self.assertEqual(fetch.check_date("2028-02-29"), "2028-02-29")

    def test_anything_else_is_refused(self):
        bad = [
            "", "2026-12", "2026-1-2", "20261222", "2026-12-22 ", " 2026-12-22", "2026-12-22\n",
            "2026-13-01", "2026-02-30", "2026-12-22T00:00:00Z", "2026/12/22", "yesterday",
            "2026-12-22' OR '1'='1", "2026-12-22'; DROP TABLE feedback;--",
            "\u0662\u0660\u0662\u0666-12-22", None, 20261222,
        ]
        for text in bad:
            with self.subTest(text=text), self.assertRaises(fetch.Refused):
                fetch.check_date(text)


class Commands(unittest.TestCase):
    def test_the_query(self):
        self.assertEqual(
            fetch.select_sql("2026-12-01"),
            "SELECT received, id, game_version, form, kind, screen, rating_balance, rating_feel, "
            "rating_interface, rating_look, rating_performance, rating_fun, size FROM feedback "
            "WHERE received >= '2026-12-01' ORDER BY received, id",
        )

    def test_the_query_refuses_a_bad_date(self):
        with self.assertRaises(fetch.Refused):
            fetch.select_sql("2026-12-01' OR 1=1 --")

    def test_the_list_command(self):
        self.assertEqual(
            fetch.list_command("2026-12-01"),
            ["wrangler", "d1", "execute", "mech-game-uploads", "--remote", "--json", "--command",
             fetch.select_sql("2026-12-01")],
        )

    def test_npx_is_told_not_to_ask(self):
        # Without `--yes` a hidden install prompt would hang the script.
        self.assertEqual(
            fetch.npx_command("/usr/bin/npx", fetch.list_command("2026-12-01")),
            ["/usr/bin/npx", "--yes", "wrangler", "d1", "execute", "mech-game-uploads", "--remote", "--json",
             "--command", fetch.select_sql("2026-12-01")],
        )

    def test_the_get_command(self):
        self.assertEqual(
            fetch.get_command(row(), "/tmp/out/0123456789abcdef.json.part"),
            ["wrangler", "r2", "object", "get",
             "mech-game-uploads/feedback/2026/12/22/0123456789abcdef.json",
             "--remote", "--file", "/tmp/out/0123456789abcdef.json.part"],
        )


class Rows(unittest.TestCase):
    def test_key_and_name(self):
        self.assertEqual(fetch.object_key(row()), "feedback/2026/12/22/0123456789abcdef.json")
        self.assertEqual(fetch.file_name(row()), "0123456789abcdef.json")
        self.assertEqual(
            fetch.object_key(row(received="2027-01-02T00:00:00Z")), "feedback/2027/01/02/0123456789abcdef.json"
        )

    def test_a_bad_id_is_refused(self):
        bad = [
            "", "0123456789abcde", "0123456789abcdef0", "0123456789ABCDEF", "0123456789abcdeg",
            "../../../etc/passwd", "0123456789abcdef\n", "0123456789abcde/", "..\\..\\0123456789", None, 7,
        ]
        for ident in bad:
            with self.subTest(ident=ident):
                with self.assertRaises(fetch.Refused):
                    fetch.object_key(row(id=ident))
                with self.assertRaises(fetch.Refused):
                    fetch.file_name(row(id=ident))
                with self.assertRaises(fetch.Refused):
                    fetch.get_command(row(id=ident), "x")

    def test_a_bad_time_is_refused(self):
        bad = [
            "", "2026-12-22", "2026-12-22 10:20:30", "2026-12-22T10:20:30", "2026-13-22T10:20:30Z",
            "2026-02-30T10:20:30Z", "../../-12-22T10:20:30Z", "2026-12-22T10:20:30Z/..",
            "2026-12-22T10:20:30.123Z\n", None, 20261222,
        ]
        for received in bad:
            with self.subTest(received=received), self.assertRaises(fetch.Refused):
                fetch.object_key(row(received=received))

    def test_a_row_without_its_columns_is_refused(self):
        with self.assertRaises(fetch.Refused):
            fetch.object_key({})


class ParseRows(unittest.TestCase):
    # The shape `wrangler d1 execute --json` prints (seen with Wrangler 4.176.2).
    OUTPUT = json.dumps([{"results": [row(), row(id="fedcba9876543210")], "success": True, "meta": {"duration": 0}}])

    def test_rows(self):
        rows = fetch.parse_rows(self.OUTPUT)
        self.assertEqual([r["id"] for r in rows], ["0123456789abcdef", "fedcba9876543210"])
        self.assertEqual(rows[0], row())

    def test_no_rows(self):
        self.assertEqual(fetch.parse_rows('[{"results": [], "success": true, "meta": {}}]'), [])

    def test_one_object_instead_of_a_list(self):
        self.assertEqual(fetch.parse_rows('{"results": [], "success": true}'), [])

    def test_anything_else_is_refused(self):
        bad = [
            "", "not json", "[]", "null", "7", '"text"', '[{"success": true}]', '[{"results": {}}]',
            '[{"results": [1, 2]}]', '[{"results": [], "success": false}]',
            '[{"results": []}, {"results": []}]', '{"error": {"text": "no"}}',
        ]
        for output in bad:
            with self.subTest(output=output), self.assertRaises(fetch.Refused):
                fetch.parse_rows(output)


class Table(unittest.TestCase):
    def test_heading_and_rows(self):
        lines = fetch.table([row(), row(id="fedcba9876543210", form=None, size=7)]).split("\n")
        self.assertEqual(len(lines), 3)
        self.assertEqual(lines[0].split(), list(fetch.HEADINGS))
        self.assertEqual(
            lines[1].split(),
            ["2026-12-22T10:20:30.123Z", "0123456789abcdef", "0.7.0", "experience", "EXP", "build",
             "3", "-", "4", "-", "5", "1", "1234"],
        )
        self.assertEqual(lines[2].split()[3], "-")
        self.assertEqual(lines[2].split()[-1], "7")

    def test_no_rows_is_the_heading_alone(self):
        self.assertEqual(fetch.table([]).split(), list(fetch.HEADINGS))

    def test_cells_hold_no_control_characters(self):
        self.assertEqual(fetch.cell("a\x1b[2Jb\nc"), "a?[2Jb?c")
        self.assertEqual(fetch.cell(None), "-")
        self.assertEqual(fetch.cell(5), "5")
        self.assertEqual(fetch.cell(True), "?")
        self.assertEqual(fetch.cell({"a": 1}), "?")
        self.assertEqual(len(fetch.cell("x" * 500)), 40)
        text = fetch.table([row(form="x\x1b]0;title\x07", screen="a\r\nb")])
        self.assertEqual(len(text.split("\n")), 2)
        self.assertNotIn("\x1b", text)
        self.assertNotIn("\r", text)


class Unpacking(unittest.TestCase):
    TEXT = b'{"format":2,"details":"caf\xc3\xa9"}'

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = folder.name

    def unpacked(self, sent, **limit):
        source, target = os.path.join(self.folder, "sent"), os.path.join(self.folder, "file")
        with open(source, "wb") as out:
            out.write(sent)
        fetch.unpack(source, target, **limit)
        with open(target, "rb") as file:
            return file.read()

    def test_packed_and_plain_files_come_out_the_same(self):
        self.assertEqual(self.unpacked(gzip.compress(self.TEXT)), self.TEXT)
        self.assertEqual(self.unpacked(self.TEXT), self.TEXT)

    def test_a_damaged_file_is_refused(self):
        packed = gzip.compress(os.urandom(5000))
        wrong_sum = packed[:-8] + bytes(8)
        for sent in (packed[:-1], packed[:2000], wrong_sum, b"\x1f\x8b", b"\x1f\x8bxxxxxxxxxxxx",
                     packed[:100] + bytes(200) + packed[300:]):
            with self.subTest(size=len(sent)), self.assertRaises(fetch.Refused):
                self.unpacked(sent)

    def test_the_limit(self):
        self.assertEqual(len(self.unpacked(gzip.compress(bytes(5000)), limit=5000)), 5000)
        with self.assertRaises(fetch.Refused):
            self.unpacked(gzip.compress(bytes(5001)), limit=5000)

    def test_the_folder_gets_the_file_unpacked_and_no_other(self):
        rows = [row(), row(id="f" * 16)]
        sent = {rows[0]["id"]: gzip.compress(self.TEXT), rows[1]["id"]: gzip.compress(self.TEXT)[:-9]}

        def wrangler(arguments, capture):
            if capture:
                return json.dumps([{"results": rows, "success": True}])
            with open(arguments[-1], "wb") as out:
                out.write(next(body for ident, body in sent.items() if ident in arguments[-1]))
            return ""

        out = os.path.join(self.folder, "out")
        printed, errors = io.StringIO(), io.StringIO()
        with mock.patch.object(fetch, "wrangler", wrangler), contextlib.redirect_stdout(printed), \
                contextlib.redirect_stderr(errors):
            self.assertEqual(fetch.main(["--since", "2026-12-01", "--out", out]), 1)
        self.assertEqual(os.listdir(out), [rows[0]["id"] + ".json"])
        with open(os.path.join(out, rows[0]["id"] + ".json"), "rb") as file:
            self.assertEqual(file.read(), self.TEXT)
        self.assertIn("1 written, 0 already there, 1 failed", printed.getvalue())
        self.assertIn("row " + "f" * 16 + ": does not unpack", errors.getvalue())


class Arguments(unittest.TestCase):
    def test_both_are_read(self):
        args = fetch.parse_args(["--since", "2026-12-01", "--out", "files"])
        self.assertEqual((args.since, args.out), ("2026-12-01", "files"))

    def test_bad_or_missing_arguments_stop_it(self):
        for argv in (
            [], ["--since", "2026-12-01"], ["--out", "files"],
            ["--since", "2026-12-1", "--out", "files"], ["--since", "x' OR '1'='1", "--out", "files"],
        ):
            with self.subTest(argv=argv), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as stopped:
                    fetch.parse_args(argv)
                self.assertEqual(stopped.exception.code, 2)


if __name__ == "__main__":
    unittest.main()
