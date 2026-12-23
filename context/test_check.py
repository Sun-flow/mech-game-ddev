#!/usr/bin/env python3
"""Tests for the pure logic in check.py. Run: python3 context/test_check.py"""

import datetime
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

    def test_a_package_question_is_not_a_definition_of_done_id(self):
        pattern = check.dod_id_pattern({"P", "UN", "UI", "S"})
        text = "P5 holds; P52.1 and P52.12 are open in P52.md. See P18. UN3 and S12."
        self.assertEqual(check.expand_ids(text, pattern), {"P5", "P18", "UN3", "S12"})
        self.assertEqual(check.expand_ids("P52.1 to P52.12, P54.1-P54.3", pattern), set())
        self.assertEqual(check.expand_ids("P1 to P3", pattern), {"P1", "P2", "P3"})
        self.assertEqual(check.expand_ids("P1 to P3.2", pattern), {"P1"})
        self.assertEqual(check.expand_ids("UI4 is one item, UN1-UN2 two", pattern),
                         {"UI4", "UN1", "UN2"})

    def test_is_package_question(self):
        self.assertTrue(check.is_package_question("P52.1"))
        for other in ("P52", "Q52", "Q52.1", "P52.", "P.1", "AP52.1"):
            self.assertFalse(check.is_package_question(other))

    def test_id_sort_key_orders_plain_and_dotted_numbers(self):
        items = ["P52.10", "Q9", "P52.2", "A12", "P7.1", "Q10", "A2"]
        self.assertEqual(sorted(items, key=check.id_sort_key),
                         ["A2", "A12", "P7.1", "P52.2", "P52.10", "Q9", "Q10"])
        self.assertEqual(check.id_sort_key("odd"), ("odd", 0, 0))

    def test_branch_name(self):
        self.assertEqual(check.branch_name("claude/x", {"GITHUB_HEAD_REF": "claude/y"}), "claude/x")
        self.assertEqual(check.branch_name("HEAD", {"GITHUB_HEAD_REF": "claude/y"}), "claude/y")
        self.assertEqual(check.branch_name("HEAD", {"GITHUB_HEAD_REF": ""}), "HEAD")
        self.assertEqual(check.branch_name("HEAD", {}), "HEAD")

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


INDEX = "\n".join([
    "| File or folder | What it holds | Limit |",
    "| --- | --- | --- |",
    "| `README.md` | the index | 700 words: reading list and index |",
    "| `todo.md` | the plan | 1,000 words: the plan |",
    "| `brief.md` | the brief | no limit: a frozen transcription |",
    "| `log/` | entries | 400 words per entry; README 300 words: one piece of work each |",
    "| `design/` | notes | 2000 words: one system per note |",
])


def limits():
    return check.index_limits(INDEX)[1]


class LimitCellTest(unittest.TestCase):
    def test_plain(self):
        self.assertEqual(check.parse_limit_cell("700 words: holds the reading list"),
                         {"limit": 700, "readme": None, "per_entry": False})

    def test_plain_without_reason_and_with_comma(self):
        self.assertEqual(check.parse_limit_cell("1,200 words")["limit"], 1200)

    def test_per_entry_with_readme(self):
        self.assertEqual(
            check.parse_limit_cell("400 words per entry; README 300 words: why"),
            {"limit": 400, "readme": 300, "per_entry": True})

    def test_no_limit(self):
        self.assertEqual(check.parse_limit_cell("no limit: generated")["limit"], None)
        self.assertIsNotNone(check.parse_limit_cell("No limit"))

    def test_missing_and_malformed(self):
        for cell in ("", "  ", "about 700", "700 lines: x", "words 700", "700words"):
            self.assertIsNone(check.parse_limit_cell(cell), cell)


class IndexLimitsTest(unittest.TestCase):
    def test_column_found_by_name_in_any_position(self):
        text = "\n".join([
            "| Limit | File or folder | What |",
            "| --- | --- | --- |",
            "| 50 words: short | `todo.md` | plan |",
        ])
        has_column, found, problems = check.index_limits(text)
        self.assertTrue(has_column)
        self.assertEqual(problems, [])
        # The first cell is the limit here, so no path is found in it.
        self.assertEqual(found, {})

    def test_reads_every_row(self):
        has_column, found, problems = check.index_limits(INDEX)
        self.assertTrue(has_column)
        self.assertEqual(problems, [])
        self.assertEqual(sorted(found), ["README.md", "brief.md", "design/", "log/", "todo.md"])

    def test_no_column_is_reported(self):
        self.assertEqual(check.index_limits("| A | B |\n| --- | --- |\n| `x.md` | y |"),
                         (False, {}, []))

    def test_missing_malformed_and_misplaced_cells_fail(self):
        text = "\n".join([
            "| File or folder | What | Limit |",
            "| --- | --- | --- |",
            "| `a.md` | a | |",
            "| `b.md` | b |",
            "| `c.md` | c | lots |",
            "| `d.md` | d | 10 words per entry: x |",
        ])
        problems = check.index_limits(text)[2]
        self.assertEqual(len(problems), 4)


class SizeTest(unittest.TestCase):
    def test_word_count(self):
        self.assertEqual(check.word_count("# A title\n\n| a | b |\n`x`  y\n"), 10)

    def test_limit_for(self):
        found = limits()
        self.assertEqual(check.limit_for("todo.md", found), ("todo.md", 1000, False))
        self.assertIsNone(check.limit_for("brief.md", found))
        self.assertIsNone(check.limit_for("other.md", found))
        self.assertEqual(check.limit_for("log/README.md", found), ("log/README.md", 300, False))
        self.assertEqual(check.limit_for("log/x.md", found), ("log/", 400, True))
        self.assertEqual(check.limit_for("design/wireframes/a.md", found), ("design/", 2000, True))
        self.assertIsNone(check.limit_for("design/mockups/a.png", found))

    def test_always_read_over_fails_near_warns(self):
        always = ["README.md", "todo.md"]
        failures, warnings, summary = check.size_findings(
            {"README.md": 701, "todo.md": 801}, limits(), always)
        self.assertEqual(len(failures), 1)
        self.assertIn("README.md is 701 words", failures[0])
        self.assertEqual(len(warnings), 1)
        self.assertIn("todo.md is 801 of 1000", warnings[0])
        self.assertEqual(summary[-1], "  Total: 1502 of 1700 words")

    def test_always_read_under_80_percent_is_quiet(self):
        failures, warnings, _summary = check.size_findings(
            {"todo.md": 800}, limits(), ["todo.md"])
        self.assertEqual((failures, warnings), ([], []))

    def test_on_demand_file_over_warns(self):
        failures, warnings, summary = check.size_findings(
            {"README.md": 900, "brief.md": 99999}, limits(), [])
        self.assertEqual(failures, [])
        self.assertEqual(len(warnings), 1)
        self.assertEqual(summary, [])

    def test_entry_folder_gives_one_warning_with_three_largest(self):
        sizes = {"log/%d.md" % n: 400 + n for n in range(1, 7)}
        sizes["log/README.md"] = 350
        sizes["log/small.md"] = 10
        failures, warnings, _summary = check.size_findings(sizes, limits(), [])
        self.assertEqual(failures, [])
        self.assertEqual(len(warnings), 2)
        folder_warning = [w for w in warnings if "6 entries" in w][0]
        self.assertIn("6.md (406), 5.md (405), 4.md (404)", folder_warning)
        self.assertNotIn("3.md", folder_warning)
        self.assertTrue(any("log/README.md is 350" in w for w in warnings))

    def test_imported_files(self):
        text = "Read:\n\n@context/README.md\n@context/todo.md\n@other.md\n"
        self.assertEqual(check.imported_files(text), ["context/README.md", "context/todo.md"])


STATUS = "\n".join([
    "# Status",
    "",
    "## Works",
    "",
    "- Two players can finish a match (2026-12-11)",
    "- Replays load",
    "  across lines (2026-11-01)",
    "- Undated one",
    "",
    "## Current release",
    "",
    "| Item | Value |",
    "| --- | --- |",
    "| Version | 0.1.0 (2026-12-01) |",
    "| Commit | abc |",
    "",
    "## Known problems",
    "",
    "- Old problem (2026-10-01)",
    "",
    "## Open questions",
    "",
    "- Not checked here",
    "",
    "```",
    "- inside a fence",
    "```",
])


class StatusTest(unittest.TestCase):
    def test_items(self):
        items = check.status_items(STATUS)
        self.assertEqual(len(items), 6)
        self.assertIn("Replays load across lines (2026-11-01)", items)
        self.assertNotIn("Not checked here", items)

    def test_undated_and_stale(self):
        today = datetime.date(2026, 12, 11)
        warnings = check.status_findings(STATUS, today, lambda day: True)
        undated = [w for w in warnings if "no (YYYY-MM-DD)" in w]
        self.assertEqual(len(undated), 2)
        stale = [w for w in warnings if "more than 14 days" in w]
        self.assertEqual(len(stale), 1)
        self.assertIn("has 2 item(s)", stale[0])
        self.assertIn("oldest 2026-10-01", stale[0])

    def test_not_stale_when_default_branch_has_not_moved(self):
        today = datetime.date(2026, 12, 11)
        warnings = check.status_findings(STATUS, today, lambda day: False)
        self.assertFalse(any("more than 14 days" in w for w in warnings))

    def test_exactly_14_days_is_not_stale(self):
        text = "## Works\n\n- A (2026-11-27)\n"
        self.assertEqual(check.status_findings(text, datetime.date(2026, 12, 11),
                                               lambda day: True), [])

    def test_undated_items_are_capped(self):
        text = "## Known problems\n\n" + "\n".join("- item %d" % n for n in range(8))
        warnings = check.status_findings(text, datetime.date(2026, 12, 11), lambda day: True)
        self.assertEqual(len(warnings), 6)
        self.assertIn("3 more undated", warnings[-1])


class EntryNameTest(unittest.TestCase):
    def test_dated_entries(self):
        for folder in ("playtests", "balance"):
            self.assertIsNone(check.entry_name_problem(folder, "2026-12-11-first-lan-test.md"))
            self.assertIsNone(check.entry_name_problem(folder, "README.md"))
            for bad in ("first.md", "2026-12-11-First.md", "2026-12-11_x.md",
                        "2026-12-11-x.txt", "2026-12-11-.md"):
                self.assertIsNotNone(check.entry_name_problem(folder, bad), bad)

    def test_release_names(self):
        for good in ("0.1.0.md", "1.12.3.md", "0.2.0-rc1.md", "0.2.0-beta.2.md"):
            self.assertIsNone(check.entry_name_problem("releases", good), good)
        for bad in ("v0.1.0.md", "0.1.md", "0.1.0", "0.1.0-.md", "2026-12-11-x.md"):
            self.assertIsNotNone(check.entry_name_problem("releases", bad), bad)

    def test_agents_without_claude(self):
        paths = ["AGENTS.md", "CLAUDE.md", "crates/sim/AGENTS.md", "tools/AGENTS.md",
                 "tools/CLAUDE.md", "docs/NOTAGENTS.md"]
        self.assertEqual(check.agents_without_claude(paths), ["crates/sim/AGENTS.md"])


class ParallelBranchTest(unittest.TestCase):
    def test_union_damage_finds_a_row_number_twice(self):
        text = "| # | Decision |\n| --- | --- |\n| A1 | old wording of it |\n| A2 | x |\n| A1 | new wording of it |\n"
        problems = check.union_damage(text)
        self.assertEqual(len(problems), 1)
        self.assertIn("A1", problems[0])

    def test_union_damage_finds_a_repeated_row_in_one_section(self):
        row = "| New | Screens | A replays list on the main menu. |"
        text = "## Unreleased\n\n| Type | Area | Change |\n| --- | --- | --- |\n%s\n%s\n" % (row, row)
        self.assertEqual(len(check.union_damage(text)), 1)

    def test_union_damage_allows_the_same_row_in_two_releases(self):
        row = "| Windows | The build is unsigned; choose More info, then Run anyway. |"
        text = "## 0.3.0\n\n### Known issues\n\n%s\n\n## 0.2.0\n\n### Known issues\n\n%s\n" % (row, row)
        self.assertEqual(check.union_damage(text), [])

    def test_union_damage_finds_a_repeated_top_heading(self):
        text = "## Unreleased\n\nnothing yet here at all\n\n## Unreleased\n"
        self.assertEqual(len(check.union_damage(text)), 1)

    def test_union_damage_finds_a_package_question_twice(self):
        text = "| # | Answer |\n| --- | --- |\n| P52.1 | one answer to it |\n| P52.1 | another answer |\n"
        problems = check.union_damage(text)
        self.assertEqual(len(problems), 1)
        self.assertIn("P52.1", problems[0])

    def test_parse_claims_reads_lists_and_ranges(self):
        work = "# Goal\n\n- Numbers: A135, Q316 to Q318\n- Next action: x\n"
        self.assertEqual(check.parse_claims(work), {"A135", "Q316", "Q317", "Q318"})
        self.assertEqual(check.parse_claims("- Numbers: none\n"), set())
        self.assertEqual(check.parse_claims("# Old work file without the line\n"), set())

    def test_claim_findings(self):
        failures, warnings = check.claim_findings(
            own={"A135", "Q316"},
            others={"claude/other": {"A135"}, "claude/third": {"Q400"}},
            used_on_main={"Q316", "A1"},
            added_here={"A135", "A136"},
        )
        self.assertEqual(len(failures), 2)
        self.assertIn("claude/other", failures[0])
        self.assertIn("Q316", failures[1])
        self.assertEqual(len(warnings), 1)
        self.assertIn("A136", warnings[0])

    def test_claim_findings_clean(self):
        self.assertEqual(check.claim_findings({"A5"}, {"b": {"A6"}}, {"A4"}, {"A5"}), ([], []))

    def test_claim_findings_count_a_written_number_like_a_claim(self):
        failures, warnings = check.claim_findings(
            own=set(), others={"claude/other": {"Q412", "P53.1"}, "claude/third": {"P54.1"}},
            used_on_main={"Q411"}, added_here={"Q412", "P53.1", "P53.2"},
        )
        self.assertEqual(len(failures), 1)
        self.assertIn("claude/other both claim or write P53.1, Q412", failures[0])
        self.assertEqual(len(warnings), 1)
        self.assertIn("Q412", warnings[0])
        self.assertNotIn("P53", warnings[0])

    def test_claim_findings_package_questions_need_no_claim(self):
        self.assertEqual(
            check.claim_findings(set(), {"b": {"P54.1"}}, {"P52.1"}, {"P53.1", "P53.2"}),
            ([], []))

    def test_other_open_branches_leave_out_this_branch_by_name_and_by_ancestry(self):
        branches = {"claude/mine": 1, "claude/base": 2, "claude/other": 3}
        self.assertEqual(check.other_open_branches(branches, "claude/mine", set()),
                         {"claude/base": 2, "claude/other": 3})
        # A detached HEAD, or a local branch named otherwise: the name matches nothing.
        self.assertEqual(check.other_open_branches(branches, "HEAD", {"claude/mine"}),
                         {"claude/base": 2, "claude/other": 3})
        self.assertEqual(
            check.other_open_branches(branches, "local-name", {"claude/mine", "claude/base"}),
            {"claude/other": 3})
        self.assertEqual(check.other_open_branches({}, "HEAD", {"gone"}), {})

    def test_a_detached_head_does_not_collide_with_its_own_branch(self):
        written = {"P53.1", "Q412"}
        branches = {"claude/mine": written, "claude/other": {"P54.1"}}
        others = check.other_open_branches(branches, "HEAD", {"claude/mine"})
        self.assertEqual(check.claim_findings({"Q412"}, others, set(), written), ([], []))
        failures, _ = check.claim_findings({"Q412"}, branches, set(), written)
        self.assertEqual(len(failures), 1)

    def test_the_rows_a_stacked_branch_carries_are_no_second_claim(self):
        # claude/above is built on this branch: it carries A232 and P77.2 from
        # where the two parted, and A233 is its own.
        mine = {"A232", "P77.2"}
        others = {"claude/above": {"A232", "A233", "P77.2"}, "claude/other": {"A231"}}
        shared = {"claude/above": {"A232", "P77.2"}}
        left = check.without_shared(others, shared)
        self.assertEqual(left, {"claude/above": {"A233"}, "claude/other": {"A231"}})
        self.assertEqual(check.claim_findings({"A232"}, left, set(), mine), ([], []))
        # A number both take after they parted still fails, and so does one
        # that a branch with no shared row takes.
        failures, _ = check.claim_findings({"A233"}, left, set(), {"A233"})
        self.assertEqual(failures, ["this branch and claude/above both claim or write A233"])
        failures, _ = check.claim_findings({"A231"}, left, set(), {"A231"})
        self.assertEqual(failures, ["this branch and claude/other both claim or write A231"])

    def test_next_free(self):
        self.assertEqual(check.next_free("A", {"A9", "A134", "Q400"}), "A135")
        self.assertEqual(check.next_free("Q", set()), "Q1")
        self.assertEqual(check.next_free("Q", {"Q411", "P52.1", "P700.3"}), "Q412")

    def test_overlap_findings_leave_out_work_and_union_files(self):
        mine = {"SPECS.md", "context/work/me.md", "PATCH_NOTES.md", "crates/a.rs"}
        others = {"claude/b": {"context/work/b.md", "PATCH_NOTES.md", "crates/a.rs", "x", "y"},
                  "claude/c": {"PATCH_NOTES.md"}}
        warnings = check.overlap_findings(mine, others)
        self.assertEqual(len(warnings), 1)
        self.assertIn("claude/b also changes crates/a.rs", warnings[0])
        self.assertIn("merge this branch first", warnings[0])

    def test_sim_findings_warn_when_two_branches_change_the_simulation(self):
        mine = ("- Sim: yes\n", set())
        others = {"claude/b": ("- Sim: no\n", {"crates/sim/src/data/units.rs"}),
                  "claude/c": ("- Sim: yes\n", set()),
                  "claude/d": ("- Sim: no\n", {"crates/ui/src/x.rs"})}
        warnings = check.sim_findings(mine, others)
        self.assertEqual(len(warnings), 2)
        self.assertIn("claude/b also changes the simulation", warnings[0])
        self.assertIn("claude/c also changes the simulation", warnings[1])

    def test_sim_findings_quiet_when_this_branch_leaves_the_simulation_alone(self):
        others = {"claude/b": ("- Sim: yes\n", set())}
        self.assertEqual(check.sim_findings(("- Sim: no\n", {"crates/ui/a.rs"}), others), [])

    def test_sim_findings_ask_for_the_line_when_simulation_code_changes(self):
        warnings = check.sim_findings(("- Sim: no\n", {"crates/sim/src/a.rs"}), {})
        self.assertEqual(len(warnings), 1)
        self.assertIn("does not say `Sim: yes`", warnings[0])


class OpenQuestionsTest(unittest.TestCase):
    HEAD = "# Questions\n\n| # | Question | Proposed default |\n| --- | --- | --- |\n"

    def test_question_rows_reads_q_and_package_rows_only(self):
        text = self.HEAD + "| Q399 | a | b |\n| P52.1 | a | b |\n| A12 | a | b |\n| P5 | a | b |\n"
        self.assertEqual(check.question_rows(text), {"Q399", "P52.1"})
        self.assertEqual(check.rows_with_letters(text, "AQ"), {"Q399", "A12"})

    def test_question_rows_skips_fenced_blocks(self):
        text = (self.HEAD + "| Q399 | a | b |\n\n```\n| P52.1 | an example | b |\n```\n\n"
                "  ```text\n| Q500 | an example | b |\n  ```\n| P52.2 | a | b |\n")
        self.assertEqual(check.question_rows(text), {"Q399", "P52.2"})

    def test_missing_question_rows_reads_nested_list_items(self):
        text = "- Changed:\n  - `x`:\n    - P53.4 added, and Q999 cited\n"
        self.assertEqual(check.missing_question_rows(text, set()), ["P53.4", "Q999"])
        self.assertEqual(check.missing_question_rows(text, {"P53.4", "Q999"}), [])

    def test_missing_question_rows_skips_fences_and_spans_only(self):
        text = ("    P60.1 on an indented line\n```\nP60.2 in a fence\n```\n"
                "- item\n    ```\n    P60.3 in a nested fence\n    ```\n`P60.4` in a span\n")
        self.assertEqual(check.missing_question_rows(text, set()), ["P60.1"])
        self.assertEqual(check.strip_fences_and_spans("a `b` c\n    d `e`\n```\nf\n```\ng"),
                         "a  c\n    d \ng")

    def test_missing_question_rows(self):
        text = "Q7 and Q8 are cited, with P52.1, P52.3 and P5.\n`P60.1` and `Q9` are in code.\n"
        self.assertEqual(check.missing_question_rows(text, {"Q7", "P52.1"}),
                         ["P52.3", "Q8", "Q9"])
        self.assertEqual(check.missing_question_rows("P52.1 to P52.3", {"P52.1", "P52.3"}), [])

    def test_open_question_findings_clean(self):
        files = {"P52.md": self.HEAD + "| Q399 | a | b |\n| P52.1 | a | b |\n",
                 "P53.md": self.HEAD + "| P53.1 | a | b |\n",
                 "refactor-small-fixes.md": self.HEAD + "| Q412 | a | b |\n",
                 "README.md": "rules, and no row\n"}
        self.assertEqual(check.open_question_findings(files, "# Open questions\n", {"Q1"}), [])

    def test_open_question_findings_row_in_the_old_file(self):
        problems = check.open_question_findings({}, self.HEAD + "| Q413 | a | b |\n", set())
        self.assertEqual(len(problems), 1)
        self.assertIn("context/open-questions.md holds 1 row(s), Q413", problems[0])
        self.assertIn("context/open-questions/", problems[0])

    def test_open_question_findings_names_and_wrong_files(self):
        files = {"P52.md": self.HEAD + "| P53.1 | a | b |\n| A7 | a | b |\n",
                 "Notes_1.md": self.HEAD + "| Q5 | a | b |\n",
                 "camera.md": self.HEAD + "| P54.1 | a | b |\n",
                 "empty.md": self.HEAD}
        problems = check.open_question_findings(files, "", set())
        self.assertEqual(len(problems), 5)
        self.assertIn("Notes_1.md is not named", problems[0])
        self.assertIn("P52.md: row P53.1 belongs in P53.md", problems[1])
        self.assertIn("P52.md: row A7 is not a question number", problems[2])
        self.assertIn("camera.md: row P54.1 belongs in P54.md", problems[3])
        self.assertIn("empty.md holds no row", problems[4])

    def test_has_leading_zero(self):
        for padded in ("Q0412", "P052.1", "P52.01", "P052.md"):
            self.assertTrue(check.has_leading_zero(padded), padded)
        for plain in ("Q410", "P50.10", "P52.1", "Q100", "P0.1", "P52.md"):
            self.assertFalse(check.has_leading_zero(plain), plain)

    def test_question_file_name_problem(self):
        for good in ("P52.md", "P7.md", "camera.md", "offending-player-rule.md", "p-values.md"):
            self.assertIsNone(check.question_file_name_problem(good), good)
        self.assertIn("leading zero: it is named P52.md",
                      check.question_file_name_problem("P052.md"))
        self.assertIn("lower case: it is named P52.md", check.question_file_name_problem("p52.md"))
        self.assertIn("sub-folder", check.question_file_name_problem("old/P52.md"))
        for bad in ("Notes_1.md", "P52a.md", "P52.1.md", "Camera.md"):
            self.assertIn("is not named", check.question_file_name_problem(bad), bad)

    def test_question_row_problem(self):
        last = check.LAST_Q_BEFORE_PACKAGE_NUMBERS
        self.assertEqual(last, 411)
        self.assertIsNone(check.question_row_problem("Q%d" % last, "52"))
        self.assertIsNone(check.question_row_problem("Q399", "52"))
        self.assertIn("is a Q number in a package's file",
                      check.question_row_problem("Q%d" % (last + 1), "52"))
        self.assertIsNone(check.question_row_problem("Q%d" % (last + 1), None))
        self.assertIsNone(check.question_row_problem("P52.10", "52"))
        self.assertIn("belongs in P53.md", check.question_row_problem("P53.1", "52"))
        self.assertIn("belongs in P54.md", check.question_row_problem("P54.1", None))
        self.assertIn("leading zero", check.question_row_problem("P52.01", "52"))
        self.assertIn("leading zero", check.question_row_problem("P052.1", "52"))
        self.assertIn("leading zero", check.question_row_problem("Q0399", "52"))
        self.assertIn("leading zero", check.question_row_problem("Q0500", None))
        self.assertIn("not a question number", check.question_row_problem("A7", "52"))

    def test_open_question_findings_new_q_row_and_padding_in_a_package_file(self):
        files = {"P52.md": self.HEAD + "| Q411 | a | b |\n| Q412 | a | b |\n| P52.01 | a | b |\n",
                 "P052.md": self.HEAD + "| P52.1 | a | b |\n",
                 "p53.md": self.HEAD + "| P53.1 | a | b |\n"}
        problems = check.open_question_findings(files, "", set())
        self.assertEqual(len(problems), 6)
        self.assertIn("P052.md writes its package number with a leading zero", problems[0])
        self.assertIn("P052.md: row P52.1 belongs in P52.md", problems[1])
        self.assertIn("P52.md: row Q412 is a Q number in a package's file", problems[2])
        self.assertIn("P52.md: row P52.01 is written with a leading zero", problems[3])
        self.assertIn("p53.md is a package's file in lower case", problems[4])
        self.assertIn("p53.md: row P53.1 belongs in P53.md", problems[5])

    def test_open_question_findings_sub_folder(self):
        files = {"old/P52.md": self.HEAD + "| P52.1 | a | b |\n",
                 "P52.md": self.HEAD + "| P52.1 | a | b |\n"}
        problems = check.open_question_findings(files, "", set())
        self.assertEqual(len(problems), 1)
        self.assertIn("context/open-questions/old/P52.md is in a sub-folder", problems[0])

    def test_open_question_findings_row_in_the_readme(self):
        example = "## Format\n\n    | # | Question |\n    | --- | --- |\n    | <number> | q |\n"
        fenced = "```\n| P52.1 | a | b |\n```\n"
        files = {"P52.md": self.HEAD + "| P52.1 | a | b |\n", "README.md": example + fenced}
        self.assertEqual(check.open_question_findings(files, "", set()), [])
        files["README.md"] = example + "\n| P52.2 | a | b |\n"
        problems = check.open_question_findings(files, "", set())
        self.assertEqual(len(problems), 1)
        self.assertIn("README.md holds a table row outside its indented Format example",
                      problems[0])

    def test_open_question_findings_row_twice_or_answered(self):
        files = {"P52.md": self.HEAD + "| Q399 | a | b |\n| P52.1 | a | b |\n| P52.1 | c | d |\n",
                 "camera.md": self.HEAD + "| Q399 | a | b |\n| Q400 | a | b |\n"}
        problems = check.open_question_findings(files, "", {"Q400"})
        self.assertEqual(len(problems), 3)
        self.assertIn("P52.md: row P52.1 is there twice", problems[0])
        self.assertIn("camera.md: row Q399 is also in P52.md", problems[1])
        self.assertIn("camera.md: row Q400 is also in context/questions-answered.md", problems[2])


class PatchNotesTest(unittest.TestCase):
    HEAD = "| Type | Area | Change |\n| --- | --- | --- |\n"

    def test_unreleased_rows_leave_out_headers_and_other_sections(self):
        text = ("## Unreleased\n\n" + self.HEAD + "| New | Units | A. |\n\n## 0.5.0 (2026-12-16)\n\n"
                + self.HEAD + "| New | Units | B. |\n")
        self.assertEqual(check.unreleased_rows(text), {"| New | Units | A. |"})
        self.assertEqual(check.unreleased_rows("## 0.5.0 (d)\n"), set())

    def test_fragment_findings(self):
        good = self.HEAD + "| Fixed | Screens | A fix. |\n"
        self.assertEqual(check.fragment_findings("2026-12-19-1200-a-fix.md", good), [])
        self.assertEqual(check.fragment_findings("README.md", "anything"), [])
        self.assertIn("named like a log entry", check.fragment_findings("fix.md", good)[0])
        self.assertIn("no row", check.fragment_findings("2026-12-19-1200-a.md", "nothing\n")[0])
        self.assertIn("area", check.fragment_findings(
            "2026-12-19-1200-a.md", self.HEAD + "| Fixed | Weather | x |\n")[0])


class PendingRowsTest(unittest.TestCase):
    """Check 20: rows that wait for a release, one file per branch."""

    NAME = "2026-12-20-2200-some-work.md"
    ROWS = "# Some work\n\n| # | Decision | Source | Specified in |\n| --- | --- | --- | --- |\n"

    def find(self, files, gathered_rows=(), added=(), is_row_id=lambda item: item.startswith("A")):
        return check.pending_row_findings("SPECS-decisions.md", "SPECS-decisions", files,
                                          set(gathered_rows), set(added), is_row_id)

    def test_a_named_file_of_new_rows_passes(self):
        files = {"README.md": "| A1 | an example |", self.NAME: self.ROWS + "| A184 | x | Q1 | 8 |\n"}
        self.assertEqual(self.find(files, gathered_rows={"A1", "A183"}), [])

    def test_a_misnamed_or_empty_file_fails(self):
        self.assertEqual(len(self.find({"some-work.md": self.ROWS + "| A184 | x | Q1 | 8 |\n"})), 1)
        self.assertEqual(len(self.find({self.NAME: self.ROWS})), 1)

    def test_a_row_of_another_kind_fails(self):
        problems = self.find({self.NAME: self.ROWS + "| Q7 | x | y | z |\n"})
        self.assertEqual(len(problems), 1)
        self.assertIn("Q7", problems[0])

    def test_a_row_written_twice_fails(self):
        other = "2026-12-20-2300-other-work.md"
        row = self.ROWS + "| A184 | x | Q1 | 8 |\n"
        self.assertEqual(len(self.find({self.NAME: row, other: row})), 1)
        self.assertEqual(len(self.find({self.NAME: row}, gathered_rows={"A184"})), 1)

    def test_a_row_added_to_the_gathered_file_fails(self):
        problems = self.find({}, gathered_rows={"A184"}, added={"A184"})
        self.assertEqual(len(problems), 1)
        self.assertIn("A184", problems[0])

    def test_an_indented_example_row_is_not_a_row(self):
        self.assertEqual(check.row_ids("    | A1 | example |\n| A2 | real |\n| P52.1 | q |"), ["A2", "P52.1"])


class MergeTest(unittest.TestCase):
    """Check 21: what a merge would conflict in."""

    def test_conflicted_paths_are_read_up_to_the_empty_line(self):
        output = "0123abcd\nSPECS.md\ncrates/sim/src/lib.rs\n\nAuto-merging SPECS.md\nCONFLICT (content)\n"
        self.assertEqual(check.merge_conflicts(output), ["SPECS.md", "crates/sim/src/lib.rs"])
        self.assertEqual(check.merge_conflicts("0123abcd\n"), [])

    def test_a_clean_merge_warns_of_nothing(self):
        self.assertEqual(check.merge_findings({"origin/main": []}, {"origin/main": []}), [])

    def test_a_conflict_and_a_union_file_each_warn(self):
        warnings = check.merge_findings({"origin/main": ["SPECS.md"], "claude/other": ["a.rs"]},
                                        {"origin/main": ["context/brief.md"]})
        self.assertEqual(len(warnings), 3)
        self.assertIn("claude/other", warnings[0])
        self.assertIn("SPECS.md", warnings[1])
        self.assertIn("context/brief.md", warnings[2])


class CommitLogTest(unittest.TestCase):
    def test_commits_parents_and_changes_are_read(self):
        out = ("\x01a1 base\n\nA\tSPECS.md\n"
               "\x01b2 a1\n\nM\tcrates/sim/src/lib.rs\nD\told name.txt\n"
               "\x01c3 b2 a1\n")
        self.assertEqual(check.parse_commit_log(out), [
            commit("a1", ["base"], [("A", "SPECS.md")]),
            commit("b2", ["a1"], [("M", "crates/sim/src/lib.rs"), ("D", "old name.txt")]),
            commit("c3", ["b2", "a1"], []),
        ])
        self.assertEqual(check.parse_commit_log(""), [])


class ReleaseBranchTest(unittest.TestCase):
    def test_named_or_adding_a_record(self):
        self.assertTrue(check.is_release_branch("release-0.6.0", set()))
        self.assertTrue(check.is_release_branch("claude/some-thread", {"context/releases/0.6.0.md", "x.md"}))
        self.assertFalse(check.is_release_branch("claude/some-thread", {"context/releases/README.md"}))
        self.assertFalse(check.is_release_branch("claude/some-thread", set()))


if __name__ == "__main__":
    unittest.main()
