import unittest
from collections import Counter

from field_comparison import record
from gate_pressure import opening


class OpeningTests(unittest.TestCase):
    def test_armed_targets_before_elimination(self):
        hits = [(2, 1, 3, 0), (4, 2, 3, 1), (8, 2, 3, 1), (9, 1, 3, 1)]
        self.assertEqual(opening(hits, 3, 9), dict(first=4, second="", sources=1, hits=2,
                                                   from_1="", from_2=4, from_3=""))
        self.assertEqual(opening(hits, 3, 10)["second"], 9)

    def test_ties_and_no_survivor_bonus(self):
        counts = Counter()
        record(counts, "open", 1, {2: 8, 3: 8}, 0,
               {(1, 2): "3", (2, 1): "", (1, 3): "", (3, 1): "", (2, 3): "3", (3, 2): ""})
        self.assertEqual(counts["open", 0, "pair", 0], 1)
        self.assertEqual(counts["open", 0, "bonus", 0], 1)
        for g in (2, 3):
            self.assertEqual(counts["open", 0, "first", g], 1)
