"""Validate one Crossroads preseason pass from ten saved krobots-run reports."""
import argparse
import csv
import re
from dataclasses import dataclass
from fractions import Fraction
from itertools import combinations, permutations
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
TEAMS = dict(L="Longwatch", S="Switchback", F="Firefly", P="Pharos")
ENTRIES = {name.lower() + "@" + name: key for key, name in TEAMS.items()}
VERSIONS = dict(L=1, S=2, F=2, P=4)
GATES = (1, 2, 3)
# Shipped deployment order, from the public 014 and 016 round reports.
ROSTERS = {
    "L": "  roster: " + "XS scout 30, " * 4 + "Sentry 147, " + "Mortar carrier 132, " * 5
         + "Skirmisher 63; spent 990 of 1000 (unused 10), standard units 120",
    "S": "  roster: " + ("Lookout 147, " * 2 + "Twin-beam runner 80, " * 2) * 2
         + "Twin-beam runner 80; spent 988 of 1000 (unused 12), standard units 0",
    "F": "  roster: " + "XS scout 30, " * 7 + "Light mortar 108, " + "Minimum armed 53, " * 10
         + "Firefly runner 75, Firefly runner 75; spent 998 of 1000 (unused 2), standard units 210",
    "P": "  roster: " + "XS scout 30, " * 6
         + "Lamp 270, Keeper 270, Lamp 270; spent 990 of 1000 (unused 10), standard units 180",
}


def check(condition, message):
    if not condition:
        raise ValueError(message)


@dataclass(frozen=True)
class Fixture:
    seed: int
    code: str
    entries: tuple[str, ...]

    @property
    def ids(self):
        return "".join(ENTRIES[entry] for entry in self.entries)

    @property
    def assignments(self):
        return set(permutations(GATES, len(self.entries)))

    @property
    def arguments(self):
        args = ["round", "--seed", str(self.seed)]
        for i, entry in enumerate(self.entries, 1):
            args.extend(["--team", f"{i}:{entry}"])
        return args


def schedule(number):
    check(1 <= number <= 6, "pass outside schedule")
    seed = 1104 + number
    check(str(seed) in (ROOT / "eval/seeds/dev-32.txt").read_text().splitlines(), "seed")
    expected = {"".join(c) for n in (2, 3) for c in combinations(TEAMS, n)}
    fixtures = {}
    with (ROOT / "sprints/planning/preseason-01.csv").open(newline="") as f:
        rows = csv.reader(f)
        check(next(rows) == "pass,seed,fixture,entrant_1,entrant_2,entrant_3".split(","), "columns")
        for p, s, code, a, b, c in rows:
            if int(p) != number:
                continue
            row = Fixture(int(s), code, (a, b, c) if c else (a, b))
            check(row.seed == seed and code in expected and code not in fixtures, code)
            check(all(e in ENTRIES for e in row.entries) and sorted(row.ids) == sorted(code), code)
            check(len(row.assignments) == 6, code)
            fixtures[code] = row
    check(fixtures.keys() == expected, "missing fixtures")
    return fixtures


class Score(NamedTuple):
    hostile: Fraction
    combat: Fraction
    bonus: Fraction
    raw: Fraction


@dataclass
class Game:
    gates: tuple[int, ...]
    ticks: int
    ending: str
    state: str
    scores: dict[str, Score]
    eliminations: dict[int, int]


def placement(scores, column="raw"):
    def points(a, b):
        x, y = getattr(a, column), getattr(b, column)
        if x == y and (a.hostile or b.hostile):
            return Fraction(1, 2)
        return int(x > y)

    return {k: sum(points(a, b) for j, b in scores.items() if j != k)
            for k, a in scores.items()}


def totals(games):
    return {key: Score(*map(sum, zip(*(game.scores[key] for game in games))))
            for key in games[0].scores}


def segment_seed(seed, gates):
    """Recompute segment_seed from the gate-sorted assignment in the report."""
    def word(n):
        return n.to_bytes(8, "little")

    data = word(seed) + word(10) + b"Crossroads" + word(len(gates))
    for gate, entrant in sorted(zip(gates, range(1, 4))):
        data += word(gate) + word(entrant)
    mask = (1 << 64) - 1
    h = 0xcbf29ce484222325
    for byte in data:
        h = ((h ^ byte) * 0x100000001b3) & mask
    h = (h + 0x9e3779b97f4a7c15) & mask
    h = ((h ^ (h >> 30)) * 0xbf58476d1ce4e5b9) & mask
    h = ((h ^ (h >> 27)) * 0x94d049bb133111eb) & mask
    return f"0x{h ^ (h >> 31):016x}"


def one(lines, prefix):
    found = [line for line in lines if line.startswith(prefix)]
    check(len(found) == 1, f"expected one {prefix!r}")
    return found[0][len(prefix):]


def score(lines, prefix):
    values = one(lines, prefix).split(" (")[0].split()
    check(values[::2] == ["hostile", "combat", "bonus", "raw"] and len(values) == 8, prefix)
    s = Score(*map(Fraction, values[1::2]))
    check(s.hostile >= 0 and s.combat <= s.hostile and s.bonus >= 0
          and s.combat + s.bonus == s.raw, f"inconsistent score {s}")
    return s


def game(row, block, build, rosters):
    assignment, *lines = block.splitlines()
    gates = tuple(map(int, assignment.split(",")))
    check(gates in row.assignments, assignment)
    for prefix, value in {
        "build": build, "rules": "draft-12, configuration: ref-12",
        "scout controller": "scout-2", "maths": "krobots-maths-1",
        "segment tick limit": "6000 (ref-12)", "compute": "unmetered",
        "random service": "krobots-team-random-v1", "field": "Crossroads",
        "competition seed": str(row.seed), "segment seed": segment_seed(row.seed, gates),
        "scripted hits": "0", "score": "official",
    }.items():
        check(one(lines, prefix + ": ") == value, f"{assignment} {prefix}")
    for prefix in ("gate ", "  coach: ", "  roster: ", "score gate ", "exact entrant "):
        check(sum(line.startswith(prefix) for line in lines) == len(gates), prefix)

    scores = {}
    for i, key in enumerate(row.ids, 1):
        name = TEAMS[key]
        prefix = f'gate {gates[i-1]}: '
        identity = one(lines, prefix)
        units = len(rosters[key].split(";")[0].split(", "))
        check(identity.startswith(f'entrant {i}, roster "{name}" ({units} units, {units} deployed), '
                                  f'program {name.lower()} v{VERSIONS[key]};'), identity)
        idx = lines.index(prefix + identity)
        check(re.fullmatch(r"  coach: [1-9]\d* calls, \d+ replacements accepted, faults \{\}",
                           lines[idx + 1]), f"coach {key}")
        check(lines[idx + 2] == rosters[key], f"roster {key}")
        scores[key] = score(lines, f"exact entrant {i}: ")
        # Check gate ownership against the independently printed box score.
        # Rounded numbers never enter the arithmetic below.
        displayed = one(lines, f"score gate {gates[i-1]}: ")
        parts = re.fullmatch(r"raw (\S+) = H (\S+) \(.*\) - F \S+ - Q \S+ \+ L (\S+)", displayed)
        s = scores[key]
        check(parts and all(abs(Fraction(value) - exact) <= Fraction(1, 2000)
                            for value, exact in zip(parts.groups(), (s.raw, s.hostile, s.bonus))),
              f"gate score {key}")

    end = re.fullmatch(r"(TickLimit|FiringClosed) after tick (\d+) \((\d+) ticks played\); "
                       r"firing closed: (no|tick \d+); contenders: \[([1-3, ]*)\]; bonus: (.+)",
                       one(lines, "ending: "))
    check(end, "ending")
    ticks = int(end[3])
    check(ticks == int(end[2]) + 1 and 0 < ticks <= 6000
          and (end[1] != "TickLimit" or ticks == 6000), "ticks")
    remaining = list(map(int, end[5].split(", "))) if end[5] else []
    check(set(remaining) <= set(gates) and len(set(remaining)) == len(remaining), "contenders")
    check(end[1] != "FiringClosed" or (end[4] != "no" and len(remaining) <= 1), "closure")
    for gate, key in zip(gates, row.ids):
        expected = min(1000, 2 * scores[key].hostile) if remaining == [gate] else 0
        check(scores[key].bonus == expected, f"survival bonus {key}")
    if len(remaining) == 1:
        bonus = scores[row.ids[gates.index(remaining[0])]].bonus
        award = re.fullmatch(rf"gate {remaining[0]}, (\S+)", end[6])
        check((award and abs(Fraction(award[1]) - bonus) <= Fraction(1, 2000))
              or (bonus == 0 and end[6] == "none"), "bonus recipient")
    else:
        check(end[6] == "none", "unexpected bonus")
    check(re.fullmatch(rf"{ticks}, controller calls: \d+, controller faults: 0",
                       one(lines, "ticks: ")), "controllers or ticks")
    state = one(lines, "final state hash: ")
    check(re.fullmatch(r"0x[0-9a-f]{16}", state), "state hash")
    eliminations = {}
    for line in lines:
        if line.startswith("elimination gate "):
            item = re.match(r"elimination gate (\d+): tick (\d+);", line)
            check(item, line)
            gate, tick = map(int, item.groups())
            check(gate in gates and gate not in eliminations and tick < ticks, line)
            eliminations[gate] = tick
    check(set(eliminations) == set(gates) - set(remaining), "eliminations")
    return Game(gates, ticks, end[1], state, scores, eliminations)


def collect(row, report, build, rosters):
    check(re.fullmatch("[0-9a-f]{12}", build), "clean build required")
    header, *blocks = report.strip().split("\nassignment: ")
    check(header.strip().splitlines() == [
        "league round (development, unmetered)", "field: Crossroads", f"seed: {row.seed}",
        "eligible gates: 1,2,3",
        *(f"team: {i}:{e}" for i, e in enumerate(row.entries, 1)),
    ], "header mismatch")
    check(len(blocks) == 6 and report.count("\nassignments: ") == 1, "incomplete round")
    blocks[-1], tail = blocks[-1].split("\nassignments: ")
    games = [game(row, block, build, rosters) for block in blocks]
    check({g.gates for g in games} == row.assignments, "assignment coverage")
    check(len({g.state for g in games}) == 6, "duplicate state")
    summary, *lines = tail.splitlines()
    check(summary == f"6/6  ticks: {sum(g.ticks for g in games)}", "round ticks")
    check(len(lines) == len(row.ids), "round totals")
    sums = totals(games)
    points = placement(sums)
    for i, key in enumerate(row.ids, 1):
        prefix = f"entrant {i}: "
        check(score(lines, prefix) == sums[key], f"{key} total")
        check(one(lines, prefix).endswith(f" raw), placement {float(points[key]):.1f}"),
              f"{key} placement")
    return games


def verify_attempts(path, fixtures, rounds):
    """Reconcile the saved successful pass and any individual reproductions."""
    played = []
    replay_ticks = 0
    with path.open(newline="") as f:
        for attempt in csv.DictReader(f):
            code, assignment = attempt["fixture"], attempt["assignment"]
            check(attempt["exit"] == attempt["stderr_bytes"] == "0", f"inspect {code}")
            args = fixtures[code].arguments
            games = rounds[code]
            if assignment:
                gates = tuple(map(int, assignment.split(",")))
                games = [g for g in games if g.gates == gates]
                check(len(games) == 1 and attempt["workers"] == "1", "replay assignment")
                args += ["--assignment", assignment]
                if "--records" in attempt["arguments"].split():
                    args += ["--records", attempt["arguments"].split()[-1]]
                replay_ticks += games[0].ticks
            else:
                played.append(code)
                args += ["--jobs", attempt["workers"]]
            check(args == attempt["arguments"].split(), f"{code} arguments")
            check(int(attempt["games"]) == len(games) and
                  int(attempt["ticks"]) == sum(g.ticks for g in games), f"{code} accounting")
    check(played == list(fixtures), "rounds missing, repeated or out of order")
    return replay_ticks


def analyze(rounds, fixtures):
    """One complete pass only. Keep fractions exact until the display step."""
    sums = {code: totals(games) for code, games in rounds.items()}
    for size in (2, 3):
        print("Pairs" if size == 2 else "Trios")
        for key in TEAMS:
            rows = [s for code, s in sums.items() if len(code) == size and key in code]
            scores = [g.scores[key] for code, games in rounds.items()
                      if len(code) == size and key in code for g in games]
            combat_margin = sum(s[key].combat - s[other].combat
                                for s in rows for other in s if other != key)
            raw = sum(s.raw for s in scores)
            bonus = sum(s.bonus for s in scores)
            awards = [sum(g.scores[key].bonus > 0 for code, games in rounds.items()
                          if len(code) == size and key in code for g in games
                          if g.gates[fixtures[code].ids.index(key)] == gate) for gate in GATES]
            print(TEAMS[key], "points", sum(placement(s)[key] for s in rows),
                  "without bonus", sum(placement(s, "combat")[key] for s in rows),
                  "raw", round(float(raw), 2), "combat margin", round(float(combat_margin), 2),
                  "awards by gate", awards, "bonus", round(float(bonus), 2),
                  "share", f"{float(bonus/raw):.1%}" if raw > 0 else "undefined")
    print("Pair, field, raw margin, change from pair, combat margin")
    for pair, head in sums.items():
        if len(pair) != 2:
            continue
        a, b = pair
        base = head[a].raw - head[b].raw
        for code, scores in sums.items():
            if a in code and b in code:
                margin = scores[a].raw - scores[b].raw
                combat = scores[a].combat - scores[b].combat
                print(pair, code, *(f"{float(x):+.2f}" for x in (margin, margin - base, combat)))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("number", type=int)
    parser.add_argument("build")
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    fixtures = schedule(args.number)
    rounds = {}
    for code, row in fixtures.items():
        path = args.directory / f"{code}.txt"
        try:
            rounds[code] = collect(row, path.read_text(encoding="utf8"), args.build, ROSTERS)
        except ValueError as error:
            raise SystemExit(f"{path}: {error}") from error
    games = [g for group in rounds.values() for g in group]
    check(len({g.state for g in games}) == len(games), "duplicate state across fixtures")
    replay_ticks = verify_attempts(args.directory / "attempts.csv", fixtures, rounds)
    print(len(games), "games,", sum(g.ticks for g in games), "ticks")
    print(replay_ticks, "replay ticks counted separately")
    analyze(rounds, fixtures)
