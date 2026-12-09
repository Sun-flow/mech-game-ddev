#!/usr/bin/env python3
"""Tests for the pure logic in check.py. Run: python3 context/test_check.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

sys.dont_write_bytecode = True

import check  # noqa: E402


def commit(sha, parents, changes):
    return {"sha": sha, "parents": parents, "changes": changes}


class CommitOrderTest(unittest.TestCase):
    def test_docs_only_history_passes(self):
        commits = [commit("a1", ["base"], [("A", "context/brief.md")])]
        self.assertEqual(check.commit_order_violations(commits), [])

    def test_code_before_spec_fails(self):
        commits = [commit("a1", ["base"], [("M", "src/main.rs")])]
        self.assertEqual(len(check.commit_order_violations(commits)), 1)

    def test_every_protected_pattern_is_caught(self):
        for path in ("src/data.txt", "tools/gen.rs", "Cargo.toml", "Cargo.lock",
                     "build.rs", "crates/sim/Cargo.toml"):
            commits = [commit("a1", ["base"], [("A", path)])]
            self.assertEqual(len(check.commit_order_violations(commits)), 1, path)

    def test_deleting_code_before_spec_fails(self):
        commits = [commit("a1", ["base"], [("D", "src/net.rs")])]
        self.assertEqual(len(check.commit_order_violations(commits)), 1)

    def test_spikes_are_exempt(self):
        commits = [commit("a1", ["base"], [("A", "spikes/grid/src/main.rs"),
                                            ("A", "spikes/grid/Cargo.toml")])]
        self.assertEqual(check.commit_order_violations(commits), [])

    def test_code_after_spec_alone_passes(self):
        commits = [
            commit("a1", ["base"], [("A", "SPECS.md")]),
            commit("a2", ["a1"], [("M", "src/main.rs"), ("M", "Cargo.toml")]),
        ]
        self.assertEqual(check.commit_order_violations(commits), [])

    def test_spec_not_alone_fails_and_does_not_unlock_code(self):
        commits = [
            commit("a1", ["base"], [("A", "SPECS.md"), ("M", "context/todo.md")]),
            commit("a2", ["a1"], [("M", "src/main.rs")]),
        ]
        self.assertEqual(len(check.commit_order_violations(commits)), 2)

    def test_spec_and_code_in_one_commit_fails(self):
        commits = [commit("a1", ["base"], [("A", "SPECS.md"), ("A", "src/lib.rs")])]
        self.assertEqual(len(check.commit_order_violations(commits)), 2)

    def test_spec_on_another_branch_does_not_unlock_this_one(self):
        commits = [
            commit("s1", ["base"], [("A", "SPECS.md")]),
            commit("b1", ["base"], [("M", "src/main.rs")]),
        ]
        self.assertEqual(len(check.commit_order_violations(commits)), 1)

    def test_merging_the_spec_in_unlocks_later_commits(self):
        commits = [
            commit("s1", ["base"], [("A", "SPECS.md")]),
            commit("b1", ["base"], [("A", "context/log/x.md")]),
            commit("m1", ["b1", "s1"], []),
            commit("b2", ["m1"], [("M", "src/main.rs")]),
        ]
        self.assertEqual(check.commit_order_violations(commits), [])

    def test_editing_the_spec_later_with_other_files_is_allowed(self):
        commits = [
            commit("a1", ["base"], [("A", "SPECS.md")]),
            commit("a2", ["a1"], [("M", "SPECS.md"), ("M", "src/main.rs")]),
        ]
        self.assertEqual(check.commit_order_violations(commits), [])


class HelperTest(unittest.TestCase):
    def test_sanitize_branch(self):
        self.assertEqual(check.sanitize_branch("claude/camera notes_v1.2"),
                         "claude-camera-notes_v1.2")

    def test_expand_ids(self):
        import re
        pattern = re.compile(r"\b(?:UN|W)\d+\b")
        self.assertEqual(check.expand_ids("see UN1-UN3 and W9, B7.1", pattern),
                         {"UN1", "UN2", "UN3", "W9"})

    def test_rows_missing_decision(self):
        table = "\n".join([
            "| ID | What | Decision |",
            "| --- | --- | --- |",
            "| L1 | a | keep |",
            "| L2 | b | |",
            "",
            "| ID | What |",
            "| --- | --- |",
            "| X1 | no decision column |",
        ])
        self.assertEqual(check.rows_missing_decision(table), ["L2"])


if __name__ == "__main__":
    unittest.main()
