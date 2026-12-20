#!/usr/bin/env python3
"""Tests for the pure functions of spec_index.py. Run: python3 context/test_spec_index.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

sys.dont_write_bytecode = True

import spec_index  # noqa: E402

TABLE = """| # | Decision | Source |
| --- | --- | --- |
| A1 | One thing. | Q260, L8 |
| A2 | Another. | Q260; D3 to D5 |
| A3 | A package's. | P52.1, P52.3 |
| A4 | A later package's. | P52.3 and P7.2 |
| A5 | No source. | |
| A6 | Too short |
"""


class SourcesTest(unittest.TestCase):
    def test_q_l_and_d_numbers(self):
        self.assertEqual(spec_index.sources_of("Q260, L8 and D12"),
                         {("Q", 260), ("L", 8), ("D", 12)})
        self.assertEqual(spec_index.sources_of("treemom, 2026-12-10"), set())

    def test_a_range_of_one_letter_is_expanded(self):
        self.assertEqual(spec_index.sources_of("Q7 to Q9"), {("Q", 7), ("Q", 8), ("Q", 9)})
        self.assertEqual(spec_index.sources_of("L3-L4"), {("L", 3), ("L", 4)})
        self.assertEqual(spec_index.sources_of("Q7 to L9"), {("Q", 7), ("L", 9)})

    def test_a_package_question(self):
        self.assertEqual(spec_index.sources_of("P52.1"), {("P", (52, 1))})
        self.assertEqual(spec_index.sources_of("Q399; P52.12"), {("Q", 399), ("P", (52, 12))})

    def test_a_definition_of_done_item_is_not_a_source(self):
        self.assertEqual(spec_index.sources_of("P5 and P18"), set())

    def test_a_package_range_within_one_package_is_expanded(self):
        self.assertEqual(spec_index.sources_of("P52.2 to P52.4"),
                         {("P", (52, 2)), ("P", (52, 3)), ("P", (52, 4))})
        self.assertEqual(spec_index.sources_of("P52.1-P52.2"), {("P", (52, 1)), ("P", (52, 2))})

    def test_a_package_range_across_packages_gives_its_two_ends(self):
        self.assertEqual(spec_index.sources_of("P52.9 to P54.2"),
                         {("P", (52, 9)), ("P", (54, 2))})


class IndexTest(unittest.TestCase):
    def test_label(self):
        self.assertEqual(spec_index.label("Q", 260), "Q260")
        self.assertEqual(spec_index.label("P", (52, 1)), "P52.1")

    def test_build_index(self):
        self.assertEqual(spec_index.build_index(TABLE), {
            ("Q", 260): [1, 2], ("L", 8): [1],
            ("D", 3): [2], ("D", 4): [2], ("D", 5): [2],
            ("P", (52, 1)): [3], ("P", (52, 3)): [3, 4], ("P", (7, 2)): [4],
        })

    def test_format_index_groups_and_orders(self):
        self.assertEqual(spec_index.format_index(spec_index.build_index(TABLE)), "\n".join([
            "- Questions: Q260: A1 A2.",
            "- Package questions: P7.2: A4, P52.1: A3, P52.3: A3 A4.",
            "- Legacy rows: L8: A1.",
            "- Design rows: D3: A2, D4: A2, D5: A2.",
        ]))

    def test_format_index_only_the_sources_asked(self):
        index = spec_index.build_index(TABLE)
        only = spec_index.sources_of("P52.3 L8 Q1")
        self.assertEqual(spec_index.format_index(index, only),
                         "- Package questions: P52.3: A3 A4.\n- Legacy rows: L8: A1.")
        self.assertEqual(spec_index.format_index(index, spec_index.sources_of("Q1")), "")
        self.assertEqual(spec_index.format_index({}), "")


if __name__ == "__main__":
    unittest.main()
