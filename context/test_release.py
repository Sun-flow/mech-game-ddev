#!/usr/bin/env python3
"""Tests for the pure edits of release.py. Run: python3 context/test_release.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

sys.dont_write_bytecode = True

import release  # noqa: E402

NOTES = """# Patch notes

Intro.

## Unreleased

| Type | Area | Change |
| --- | --- | --- |
| Fixed | Online | A fix. |
| Changed | Match | Every player in a match needs the new version. |
| New | Screens | A screen. |
| Changed | Camera | A zoom. |

## 0.4.0 (2026-12-14)

Old.
"""


class PatchNotesTest(unittest.TestCase):
    def test_rows_move_under_the_version_in_type_order(self):
        text = release.roll_patch_notes(NOTES, "0.4.0", "0.5.0", "2026-12-16", "The build.")
        section = release.version_section(text, "0.5.0")
        self.assertIn("The build. Every player in a match needs 0.5.0.", section)
        rows = [line for line in section.splitlines() if line.startswith("| ") and "---" not in line]
        self.assertEqual(
            [row.split("|")[1].strip() for row in rows[1:5]], ["New", "Changed", "Changed", "Fixed"]
        )
        self.assertIn("| Changed | Match | Every player in a match needs 0.5.0. |", section)
        self.assertIn("A 0.4.0 player and a 0.5.0 player cannot play each other.", section)
        self.assertNotIn("## Unreleased", text)
        self.assertIn("Intro.\n\n## 0.5.0 (2026-12-16)", text)
        self.assertIn("## 0.4.0 (2026-12-14)\n\nOld.", text)

    def test_known_issues_written_ahead_are_kept(self):
        notes = NOTES.replace(
            "| Changed | Camera | A zoom. |\n",
            "| Changed | Camera | A zoom. |\n\n### Known issues\n\n| Area | Issue | Workaround |\n"
            "| --- | --- | --- |\n| Online | Breaks in this version. | None. |\n",
        )
        section = release.version_section(
            release.roll_patch_notes(notes, "0.4.0", "0.5.0", "2026-12-16", None), "0.5.0"
        )
        self.assertIn("| Online | Breaks in 0.5.0. | None. |", section)
        self.assertNotIn("still apply", section)

    def test_rows_from_patch_notes_files_join_the_unreleased_rows(self):
        fragments = [
            ("2026-12-19-1200-a.md", "# A\n\n" + release.TABLE_HEAD + "\n| Fixed | Units | A unit fix. |\n"),
            ("2026-12-19-1300-b.md", release.TABLE_HEAD + "\n| New | Techs | A tech. |\n\n"
             "| Area | Issue | Workaround |\n| --- | --- | --- |\n| Units | Odd in this version. | None. |\n"),
        ]
        text = release.roll_patch_notes(NOTES, "0.4.0", "0.5.0", "2026-12-16", None, fragments)
        section = release.version_section(text, "0.5.0")
        rows = [line.split("|")[1].strip() for line in section.splitlines()
                if line.startswith("| ") and "---" not in line and "Type" not in line][:6]
        self.assertEqual(rows, ["New", "New", "Changed", "Changed", "Fixed", "Fixed"])
        self.assertLess(section.index("| Fixed | Online |"), section.index("| Fixed | Units |"))
        self.assertIn("| Units | Odd in 0.5.0. | None. |", section)
        self.assertIn("still apply", section)

    def test_patch_notes_files_alone_need_no_unreleased_section(self):
        notes = NOTES.split("## Unreleased")[0] + "## 0.4.0" + NOTES.split("## 0.4.0")[1]
        fragments = [("x.md", release.TABLE_HEAD + "\n| Changed | Balance | Chaff HP 100 to 110. |\n")]
        text = release.roll_patch_notes(notes, "0.4.0", "0.5.0", "2026-12-16", None, fragments)
        self.assertIn("Intro.\n\n## 0.5.0 (2026-12-16)", text)
        self.assertIn("| Changed | Balance | Chaff HP 100 to 110. |", text)
        self.assertIn("## 0.4.0 (2026-12-14)\n\nOld.", text)
        with self.assertRaises(release.ReleaseError):
            release.roll_patch_notes(notes, "0.4.0", "0.5.0", "2026-12-16", None, [])

    def test_a_bad_row_in_a_patch_notes_file_is_refused(self):
        for row in ("| Tweaked | Units | x |", "| New | Weather | x |", "| New | Units |"):
            with self.assertRaises(release.ReleaseError):
                release.read_fragments([("x.md", release.TABLE_HEAD + "\n" + row + "\n")])

    def test_pending_lists_both_sources_in_type_order(self):
        table = release.pending_table(NOTES, [("x.md", release.TABLE_HEAD + "\n| New | Techs | A tech. |\n")])
        kinds = [line.split("|")[1].strip() for line in table.splitlines()[2:]]
        self.assertEqual(kinds, ["New", "New", "Changed", "Changed", "Fixed"])

    def test_an_empty_unreleased_section_is_refused(self):
        empty = NOTES.split("| Fixed")[0] + "\n## 0.4.0 (2026-12-14)\n"
        with self.assertRaises(release.ReleaseError):
            release.roll_patch_notes(empty, "0.4.0", "0.5.0", "2026-12-16", None)

    def test_an_unknown_type_is_refused(self):
        with self.assertRaises(release.ReleaseError):
            release.roll_patch_notes(NOTES.replace("| Fixed |", "| Tweaked |"), "0.4.0", "0.5.0", "d", None)

    def test_release_notes_leave_out_the_heading(self):
        text = release.roll_patch_notes(NOTES, "0.4.0", "0.5.0", "2026-12-16", None)
        notes = release.release_notes(text, "0.5.0")
        self.assertTrue(notes.startswith("Every player in a match needs 0.5.0."))
        self.assertIn("mech-game-0.5.0-linux-x86_64.zip", notes)


class VersionTest(unittest.TestCase):
    def test_cargo_toml(self):
        toml = '[workspace]\nmembers = []\n\n[workspace.package]\n# note\nversion = "0.4.0"\nedition = "2024"\n'
        self.assertEqual(release.workspace_version(toml), "0.4.0")
        self.assertIn('version = "0.5.0"', release.set_workspace_version(toml, "0.4.0", "0.5.0"))

    def test_lock_raises_only_workspace_crates(self):
        lock = (
            'version = 4\n\n[[package]]\nname = "game"\nversion = "0.4.0"\ndependencies = [\n "x",\n]\n\n'
            '[[package]]\nname = "x"\nversion = "0.4.0"\nsource = "registry+https://example"\n\n'
            '[[package]]\nname = "sim"\nversion = "0.4.0"\n'
        )
        result, count = release.set_lock_versions(lock, "0.4.0", "0.5.0")
        self.assertEqual(count, 2)
        self.assertIn('name = "x"\nversion = "0.4.0"', result)
        self.assertIn('name = "sim"\nversion = "0.5.0"', result)

    def test_readme_txt_title_and_rule(self):
        text = release.readme_txt_title("Mech Game Dev 0.9.0\n===================\n\nBody", "0.9.0", "0.10.0")
        self.assertTrue(text.startswith("Mech Game Dev 0.10.0\n====================\n"))


class RecordTest(unittest.TestCase):
    def test_known_problems_carry_forward(self):
        old = "# 0.4.0\n\n| Field | Value |\n| --- | --- |\n\n| Known problem | Platform | Since | Tracked in |\n| --- | --- | --- | --- |\n| A | both | 0.2.0 | x |\n"
        record = release.release_record("0.5.0", "2026-12-16", old, "not run | none")
        self.assertTrue(record.endswith("| A | both | 0.2.0 | x |\n"))
        self.assertIn("| Windows | CI | mech-game-0.5.0-windows-x86_64.zip |", record)


class GatherRowsTest(unittest.TestCase):
    TABLE = "# Decisions\n\n| # | Decision |\n| --- | --- |\n| A1 | one |\n| A2 | two |\n"

    def test_rows_move_to_the_end_in_file_order(self):
        fragments = [("2026-12-20-1000-a.md", "# A\n\n| # | Decision |\n| --- | --- |\n| A4 | four |\n"),
                     ("2026-12-20-1100-b.md", "# B\n\n| # | Decision |\n| --- | --- |\n| A3 | three |\n")]
        text, moved = release.gather_rows(self.TABLE, fragments, "SPECS-decisions.md")
        self.assertEqual(moved, 2)
        self.assertEqual(text, self.TABLE + "| A4 | four |\n| A3 | three |\n")

    def test_no_file_changes_nothing(self):
        self.assertEqual(release.gather_rows(self.TABLE, [], "SPECS-decisions.md"), (self.TABLE, 0))

    def test_a_number_written_twice_is_an_error(self):
        for row in ("| A2 | again |", "| A3 | q |\n| A3 | q |"):
            with self.assertRaises(release.ReleaseError):
                release.gather_rows(self.TABLE, [("x.md", row + "\n")], "SPECS-decisions.md")

    def test_package_questions_and_line_endings_are_kept(self):
        table = self.TABLE.replace("\n", "\r\n")
        package = "P%d.1" % 52  # a package question, built here so check 5 does not read it as one
        text, moved = release.gather_rows(table, [("x.md", "| %s | q |\n| A9 | r |\n" % package)], "t.md")
        self.assertEqual(moved, 2)
        self.assertTrue(text.endswith("| A2 | two |\r\n| %s | q |\r\n| A9 | r |\r\n" % package))

    def test_relative_links_hold_from_the_table(self):
        row = "| A3 | [note](../decisions/n.md), [site](https://example.com/a), [here](#top) |\n"
        text, _ = release.gather_rows(self.TABLE, [("x.md", row)], "context/questions-answered.md",
                                      "context/questions-answered")
        self.assertIn("[note](decisions/n.md), [site](https://example.com/a), [here](#top)", text)
        text, _ = release.gather_rows(self.TABLE, [("x.md", "| A3 | [w](../context/work/README.md) |\n")],
                                      "SPECS-decisions.md", "SPECS-decisions")
        self.assertIn("[w](context/work/README.md)", text)

    def test_a_table_that_is_not_last_is_an_error(self):
        with self.assertRaises(release.ReleaseError):
            release.gather_rows(self.TABLE + "\nA closing line.\n", [("x.md", "| A3 | three |\n")], "t.md")


class RepeatsAndLinksTest(unittest.TestCase):
    def test_a_row_written_by_two_pieces_of_work_is_listed_once(self):
        both = "| Changed | Online | Every player in a match needs the new version. |\n"
        fragments = [("a.md", release.TABLE_HEAD + "\n" + both), ("b.md", release.TABLE_HEAD + "\n" + both)]
        text = release.roll_patch_notes(NOTES, "0.4.0", "0.5.0", "2026-12-16", "", fragments)
        self.assertEqual(text.count("| Changed | Online | Every player in a match needs 0.5.0. |"), 1)
        self.assertEqual(release.without_repeats(["| a |  b |", "| a | b |", "| c |"]), ["| a |  b |", "| c |"])

    def test_a_log_entry_links_to_the_patch_notes_once_its_file_is_gathered(self):
        text = "- [notes](../../patch-notes/a.md), [kept](../../patch-notes/README.md), [site](https://example.com)\n"
        moved = release.gathered_links(text, "context/log/a.md", {"a.md"})
        self.assertEqual(
            moved, "- [notes](../../PATCH_NOTES.md), [kept](../../patch-notes/README.md), [site](https://example.com)\n")

    def test_a_note_links_to_the_answered_table_once_its_rows_are_gathered(self):
        text = "- [answers](../questions-answered/a.md), [kept](../questions-answered/b.md)\n"
        moved = release.gathered_links(text, "context/decisions/d.md", {"a.md"},
                                       "context/questions-answered", "context/questions-answered.md")
        self.assertEqual(moved, "- [answers](../questions-answered.md), [kept](../questions-answered/b.md)\n")


class StatusRowTest(unittest.TestCase):
    def test_the_new_row_adds_at_most_four_words(self):
        # status.md is read by every session and has a word limit (check 10);
        # the release must not push it over.
        old_row = "| 0.5.0 | `6e2b4b7` ([record](releases/0.5.0.md)) | Windows, Linux zips on [GitHub Releases](u) | yes (2026-12-16) |"
        status = "x\n" + old_row + "\nWindows builds: 0.2.0 to 0.5.0 go out unsigned\n"
        new = release.status_update(status, "0.5.0", "0.6.0", "2026-12-20")
        self.assertIn("| 0.6.0 | tagged `v0.6.0` ([record](releases/0.6.0.md)) |", new)
        self.assertIn("0.2.0 to 0.6.0 go", new)
        self.assertLessEqual(len(new.split()) - len(status.split()), 4)


if __name__ == "__main__":
    unittest.main()
