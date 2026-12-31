import re
import unittest
from fractions import Fraction

from preseason import ROOT, Fixture, Score, collect, placement, schedule, totals, ROSTERS

PAIR = (ROOT / "docs/eval/round-1119-two.txt").read_text(encoding="utf8")
TRIO = (ROOT / "docs/eval/016-pharos-three.txt").read_text(encoding="utf8")


def lp(number):
    """Put six synthetic LP games in an archived report's layout."""
    row = schedule(number)["LP"]
    report = PAIR.replace("1119", str(row.seed))
    for i, key in enumerate(row.ids, 1):
        old = ("longwatch@Longwatch", "switchback@Switchback")[i-1]
        report = report.replace(old, row.entries[i-1])
        name = row.entries[i-1].split("@")[1]
        n, version = (11, 1) if key == "L" else (9, 4)
        report = re.sub(rf'entrant {i}, roster .*?; picture:',
                        f'entrant {i}, roster "{name}" ({n} units, {n} deployed), '
                        f'program {name.lower()} v{version}; picture:', report)
        report = re.sub(rf'(entrant {i}, roster .*\n.*\n)  roster: .*',
                        rf'\g<1>{ROSTERS[key]}', report)
        points = 20 if key == "L" else 15
        for kind, value, suffix in [("exact ", points, ""), ("", 6 * points,
                f" ({6*points}.000 raw), placement {float(key == 'L'):.1f}")]:
            report = re.sub(rf"^{kind}entrant {i}: .*",
                            f"{kind}entrant {i}: hostile {value} combat {value} bonus 0 raw {value}{suffix}",
                            report, flags=re.M)
    from preseason import segment_seed
    def update_game(m):
        gates = tuple(map(int, m[1].split(",")))
        block = re.sub(r"segment seed: 0x\w+", "segment seed: " + segment_seed(row.seed, gates), m[0])
        block = re.sub(r"contenders: .*", "contenders: []; bonus: none", block)
        block = re.sub(r"elimination gate .*",
                       "\n".join(f"elimination gate {g}: tick 500;" for g in gates), block)
        for gate, key in zip(gates, row.ids):
            v = 20 if key == "L" else 15
            block = re.sub(rf"score gate {gate}: [^\n]*",
                           f"score gate {gate}: raw {v} = H {v} (hit {v}) - F 0 - Q 0 + L 0", block)
        return block

    return row, re.sub(r"assignment: (\d,\d)\n.*?(?=\nassignment)", update_game, report, flags=re.S)


class CollectorTests(unittest.TestCase):
    def test_swap(self):
        for number, ids in [(1, "PL"), (2, "LP")]:
            row, report = lp(number)
            self.assertEqual(row.ids, ids)
            sums = totals(collect(row, report, "dc1107521ecc", ROSTERS))
            self.assertEqual((sums["L"].raw, sums["P"].raw), (120, 90))
            self.assertEqual(sums["L"].raw - sums["P"].raw, 30)
            self.assertEqual(placement(sums), {"L": 1, "P": 0})

    def test_reject(self):
        row, report = lp(1)
        for before, after in [
            ("team: 1:pharos", "team: 1:longwatch"), ("score: official", "score: diagnostic"),
            ("assignment: 1,2", "assignment: 1,3"), ("segment seed: 0x", "segment seed: 0x0"),
            ("exact entrant 1", "exact entrant 2"), ("placement 1.0", "placement 0.0"),
            ("hostile 120", "hostile 121"), ("v4;", "v5;"), ("build: dc", "build: ab"),
            ("ending: FiringClosed", "ending: failed"), ("Lamp", "Keeper"),
            ("raw 15", "raw 16"), ("final state hash:", "missing:"), ("= H 15", "= H 20"),
            ("contenders: []", "contenders: [1]"),
        ]:
            with self.subTest(before=before), self.assertRaises(ValueError):
                collect(row, report.replace(before, after, 1), "dc1107521ecc", ROSTERS)
        with self.assertRaises(ValueError):
            collect(row, report.split("assignment: 3,2")[0], "dc1107521ecc", ROSTERS)
        blocks = report.split("\nassignment: ")
        blocks[2] = blocks[1]
        with self.assertRaisesRegex(ValueError, "coverage"):
            collect(row, "\nassignment: ".join(blocks), "dc1107521ecc", ROSTERS)

    def test_tick_limit(self):
        row, report = lp(1)
        ticks = int(re.search(r"^ticks: (\d+)", report, re.M)[1])
        report = re.sub(r"ending: .*", "ending: TickLimit after tick 5999 (6000 ticks played); "
                        "firing closed: no; contenders: [1, 2]; bonus: none", report, count=1)
        report = re.sub(r"elimination gate .*\n", "", report, count=2)
        report = report.replace(f"ticks: {ticks},", "ticks: 6000,", 1)
        report = re.sub(r"6/6  ticks: (\d+)", lambda m: f"6/6  ticks: {int(m[1])+6000-ticks}", report)
        self.assertEqual(collect(row, report, "dc1107521ecc", ROSTERS)[0].ticks, 6000)

    def test_archives(self):
        ls = Fixture(1119, "LS", schedule(1)["LS"].entries)
        sfp = Fixture(1101, "SFP", ("pharos@Pharos", "switchback@Switchback", "firefly@Firefly"))
        self.assertEqual(totals(collect(ls, PAIR, "dc1107521ecc", ROSTERS))["L"].raw,
                         Fraction(90303, 10))
        sums = totals(collect(sfp, TRIO, "7070e222c58e", ROSTERS))
        self.assertEqual(placement(sums), {"F": 2, "P": 1, "S": 0})
        self.assertEqual(sums["F"].raw, Fraction(5451571, 560))

    def test_placement(self):
        zero = Score(0, 0, 0, 0)
        scores = dict(a=zero, b=zero, c=Score(1, -1, 1, 0))
        self.assertEqual(placement(scores), dict(a=0.5, b=0.5, c=1))
        self.assertEqual(placement(scores, "combat"), dict(a=1, b=1, c=0))
        self.assertEqual(placement(dict(a=zero, b=Score(0, 0, Fraction(1, 10000),
                                                        Fraction(1, 10000)))), dict(a=0, b=1))
