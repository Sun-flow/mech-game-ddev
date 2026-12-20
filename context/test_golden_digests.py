#!/usr/bin/env python3
"""Tests for the pure functions of golden_digests.py. Run: python3 context/test_golden_digests.py"""

import contextlib
import io
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

sys.dont_write_bytecode = True

import golden_digests  # noqa: E402

BASE = [
    "digest striker-v-chaff 0 aa",
    "digest striker-v-chaff 30 ab",
    "result striker-v-chaff win 0",
    "digest rr8-1 0 ba 1",
    "result rr8-1 draw - 1",
]
NEW = [
    "digest third-1 0 ca",
    "result third-1 win 1",
]


def compared(old, new, declares):
    """compare()'s status and what it printed, with the branch's word on the simulation given."""
    asked = []

    def declares_sim(base):
        asked.append(base)
        return declares

    real = golden_digests.declares_sim
    golden_digests.declares_sim = declares_sim
    out = io.StringIO()
    try:
        with contextlib.redirect_stdout(out):
            status = golden_digests.compare(old, new, "abc123")
    finally:
        golden_digests.declares_sim = real
    return status, out.getvalue(), asked


class ScenarioOfTest(unittest.TestCase):
    def test_the_scenario_is_the_second_word(self):
        self.assertEqual(golden_digests.scenario_of("digest third-1 30 ab"), "third-1")
        self.assertEqual(golden_digests.scenario_of("result rr8-1 draw - 1"), "rr8-1")

    def test_a_line_of_one_word_or_none_has_no_scenario(self):
        self.assertEqual(golden_digests.scenario_of("digest"), "")
        self.assertEqual(golden_digests.scenario_of(""), "")


class WithoutNewScenariosTest(unittest.TestCase):
    def test_lines_of_a_scenario_the_base_lists_are_kept_in_order(self):
        kept, added = golden_digests.without_new_scenarios(BASE, BASE)
        self.assertEqual(kept, BASE)
        self.assertEqual(added, [])

    def test_a_scenario_the_base_does_not_list_is_left_out_and_named_once(self):
        kept, added = golden_digests.without_new_scenarios(BASE, BASE + NEW)
        self.assertEqual(kept, BASE)
        self.assertEqual(added, ["third-1"])

    def test_new_scenarios_are_named_in_the_order_they_come(self):
        new = ["digest zeta 0 aa"] + BASE[:3] + ["digest alpha 0 bb", "result zeta win 0"] + BASE[3:]
        kept, added = golden_digests.without_new_scenarios(BASE, new)
        self.assertEqual(kept, BASE)
        self.assertEqual(added, ["zeta", "alpha"])

    def test_a_changed_line_of_a_known_scenario_is_kept(self):
        changed = [BASE[0], "digest striker-v-chaff 30 ff"] + BASE[2:]
        kept, added = golden_digests.without_new_scenarios(BASE, changed + NEW)
        self.assertEqual(kept, changed)
        self.assertEqual(added, ["third-1"])

    def test_a_scenario_the_new_build_dropped_is_not_put_back(self):
        kept, added = golden_digests.without_new_scenarios(BASE, BASE[:3])
        self.assertEqual(kept, BASE[:3])
        self.assertEqual(added, [])

    def test_with_an_empty_base_every_scenario_is_new(self):
        kept, added = golden_digests.without_new_scenarios([], BASE)
        self.assertEqual(kept, [])
        self.assertEqual(added, ["striker-v-chaff", "rr8-1"])


class CompareTest(unittest.TestCase):
    def test_the_same_lines_pass_without_asking_what_the_branch_says(self):
        status, printed, asked = compared(BASE, list(BASE), False)
        self.assertEqual(status, 0)
        self.assertEqual(printed, "OK: the 5 lines of the golden digests match the base's\n")
        self.assertEqual(asked, [])

    def test_a_new_scenario_is_named_and_not_compared(self):
        status, printed, asked = compared(BASE, BASE + NEW, False)
        self.assertEqual(status, 0)
        self.assertEqual(
            printed.splitlines(),
            ["New scenarios, not compared: third-1",
             "OK: the 5 lines of the golden digests match the base's"],
        )
        self.assertEqual(asked, [])

    def test_a_changed_line_fails_when_the_branch_does_not_say_so(self):
        changed = [BASE[0], "digest striker-v-chaff 30 ff"] + BASE[2:]
        status, printed, asked = compared(BASE, changed + NEW, False)
        self.assertEqual(status, 1)
        self.assertEqual(asked, ["abc123"])
        self.assertIn("-digest striker-v-chaff 30 ab", printed)
        self.assertIn("+digest striker-v-chaff 30 ff", printed)
        self.assertIn("FAIL: 2 lines of the golden digests changed", printed)
        self.assertNotIn("+digest third-1", printed)

    def test_a_changed_line_passes_when_the_branch_says_it_changes_the_simulation(self):
        changed = [BASE[0], "digest striker-v-chaff 30 ff"] + BASE[2:]
        status, printed, asked = compared(BASE, changed, True)
        self.assertEqual(status, 0)
        self.assertEqual(asked, ["abc123"])
        self.assertIn("OK: 2 lines of the golden digests changed", printed)

    def test_a_scenario_the_new_build_dropped_is_a_difference(self):
        status, printed, _ = compared(BASE, BASE[:3], False)
        self.assertEqual(status, 1)
        self.assertIn("FAIL: 2 lines of the golden digests changed", printed)


if __name__ == "__main__":
    unittest.main()
