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
        self.assertIn("## Unreleased\n\n| Type | Area | Change |\n| --- | --- | --- |\n\n## 0.5.0", text)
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


if __name__ == "__main__":
    unittest.main()
