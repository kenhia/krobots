import unittest
from collections import Counter
from fractions import Fraction

from preseason_audit import appearances, compare, difference, read_pass, summarize


class AuditTests(unittest.TestCase):
    def test_ties(self):
        self.assertEqual(difference(-1, 0), "tie gained")
        self.assertEqual(difference(0, 1), "tie lost")
        self.assertEqual(difference(0, 0), "unchanged")
        self.assertEqual(difference(Fraction(-1, 100000), 1), "reversal")

    def test_known_pass(self):
        fixtures, rounds = read_pass(1)
        rows = list(summarize(fixtures, rounds))
        self.assertEqual(len(rows), 24)
        self.assertEqual([sum(r[f"gate{i}"] for r in rows if len(r["fixture"]) == 3)
                          for i in (1, 2, 3)], [14, 9, 1])
        self.assertEqual({(c["pair"], c["guest"]) for c in compare(fixtures, rounds)
                          if c["order"] == "reversal"},
                         {("LS", "F"), ("LS", "P"), ("SP", "L"), ("SP", "F")})
        lf = next(r for r in rows if r["fixture"] == "LF" and r["team"] == "L")
        self.assertEqual((lf["points"], lf["no_bonus_points"]), (0, 1))
        self.assertEqual(lf["raw_margin"], Fraction("-1682.7"))

    def test_mapping(self):
        fixtures, rounds = read_pass(1)
        games = list(appearances(fixtures, rounds))
        self.assertEqual(len(games), 144)
        lp = [g for g in games if g["fixture"] == "LP" and g["assignment"] == "21"]
        self.assertEqual([(g["team"], g["gate"], g["empty"]) for g in lp],
                         [("P", 2, 3), ("L", 1, 3)])
        totals = Counter((len(g["fixture"]), g["team"], g["gate"]) for g in games)
        self.assertEqual(len(totals), 24)
        self.assertEqual(set(totals.values()), {6})
        trio3 = [g for g in games if len(g["fixture"]) == 3 and g["gate"] == 3]
        self.assertEqual(sum(g["first_out"] for g in trio3), 15)
        self.assertEqual(sum(g["top_combat"] for g in trio3), 6)
