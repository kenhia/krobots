"""Rebuild the Crossroads preseason audit from complete, checked passes."""
import argparse
import csv
import io
from collections import Counter, defaultdict
from fractions import Fraction
from statistics import mean
from pathlib import Path

from preseason import ROOT, TEAMS, GATES, ROSTERS, check, collect, placement, schedule, totals, verify_attempts

ARCHIVE = ROOT / "docs/eval/preseason-01"
BUILD = "06e8b4143972"


def read_pass(number):
    folder = ARCHIVE / f"pass-{number}"
    fixtures = schedule(number)
    rounds = {code: collect(row, (folder / f"{code}.txt").read_text(encoding="utf8"), BUILD, ROSTERS)
              for code, row in fixtures.items()}
    verify_attempts(folder / "attempts.csv", fixtures, rounds)
    return fixtures, rounds


def difference(a, b):
    if a == b == 0:
        return "unchanged"
    if a == 0:
        return "tie lost"
    if b == 0:
        return "tie gained"
    return "reversal" if (a > 0) != (b > 0) else "unchanged"


def compare(fixtures, rounds):
    sums = {code: totals(games) for code, games in rounds.items()}
    for pair, duel in sums.items():
        if len(pair) != 2:
            continue
        a, b = pair
        for trio, field in sums.items():
            if len(trio) != 3 or a not in trio or b not in trio:
                continue
            guest, = set(trio) - set(pair)
            raw = duel[a].raw - duel[b].raw
            full = field[a].raw - field[b].raw
            combat = duel[a].combat - duel[b].combat
            other = field[a].combat - field[b].combat
            yield dict(seed=fixtures[pair].seed, pair=pair, guest=guest, trio=trio,
                       pair_raw_margin=raw, trio_raw_margin=full, change=full-raw,
                       order=difference(raw, full), pair_combat_margin=combat,
                       trio_combat_margin=other, combat_order=difference(combat, other))


def summarize(fixtures, rounds):
    for code, games in rounds.items():
        row = fixtures[code]
        scores = totals(games)
        points = placement(scores)
        without = placement(scores, "combat")
        for i, key in enumerate(row.ids):
            score = scores[key]
            opponents = [s for k, s in scores.items() if k != key]
            awards = Counter(g.gates[i] for g in games if g.scores[key].bonus > 0)
            yield dict(seed=row.seed, fixture=code, team=key, entrant=i+1, points=points[key],
                       no_bonus_points=without[key], **score._asdict(),
                       raw_margin=sum(score.raw - s.raw for s in opponents),
                       combat_margin=sum(score.combat - s.combat for s in opponents),
                       gate1=awards[1], gate2=awards[2], gate3=awards[3])


def appearances(fixtures, rounds):
    for code, games in rounds.items():
        row = fixtures[code]
        for game in games:
            empty = next((g for g in GATES if g not in game.gates), "")
            first = min(game.eliminations.values(), default=None)
            best = max(score.combat for score in game.scores.values())
            for i, key in enumerate(row.ids):
                gate = game.gates[i]
                yield dict(seed=row.seed, fixture=code, ids=row.ids,
                           assignment="".join(map(str, game.gates)), empty=empty,
                           team=key, entrant=i+1, gate=gate,
                           eliminated=game.eliminations.get(gate, ""),
                           first_out=int(first is not None and game.eliminations.get(gate) == first),
                           top_combat=int(game.scores[key].combat == best),
                           **game.scores[key]._asdict())


def by_id(rows):
    """Hold the opponents fixed. Different IDs also have different seeds."""
    groups = defaultdict(list)
    for r in rows:
        groups[r["fixture"], r["team"], r["entrant"]].append(r)
    for (fixture, team, entrant), group in sorted(groups.items()):
        yield dict(fixture=fixture, team=team, entrant=entrant, rounds=len(group),
                   seeds=" ".join(str(r["seed"]) for r in group),
                   mean_points=mean(Fraction(r["points"]) for r in group),
                   mean_raw_margin=mean(r["raw_margin"] for r in group))


def display(rows, comparisons):
    for size in (2, 3):
        group = [r for r in rows if len(r["fixture"]) == size]
        for seed in sorted({r["seed"] for r in group}) + ["all"]:
            subset = [r for r in group if seed == "all" or r["seed"] == seed]
            print(f"{seed} / {size} teams")
            for team in TEAMS:
                entry = [r for r in subset if r["team"] == team]
                def total(field):
                    return sum(r[field] for r in entry)
                print(team, "points", total("points"), "without", total("no_bonus_points"),
                      "raw", f"{float(total('raw')):.2f}",
                      "combat margin", f"{float(total('combat_margin')):+.2f}",
                      "bonus", f"{float(total('bonus')):.2f}",
                      "awards", [total(f"gate{g}") for g in GATES])
            print("Gate awards", [sum(r[f"gate{g}"] for r in subset) for g in GATES])
    for seed in sorted({r["seed"] for r in comparisons}):
        subset = [r for r in comparisons if r["seed"] == seed]
        print(seed, dict(Counter(r["order"] for r in subset)),
              [r["pair"] + "+" + r["guest"] for r in subset if r["order"] == "reversal"])


def audit(numbers, output):
    data = [read_pass(n) for n in numbers]
    states = [g.state for _, rounds in data for games in rounds.values() for g in games]
    check(len(set(states)) == len(states) == len(numbers)*60, "duplicate game or incomplete pass")
    rows = [r for fixtures, rounds in data for r in summarize(fixtures, rounds)]
    comparisons = [r for fixtures, rounds in data for r in compare(fixtures, rounds)]
    games = [r for fixtures, rounds in data for r in appearances(fixtures, rounds)]
    check(len(comparisons) == len(numbers)*12 and len(games) == len(numbers)*144, "coverage")
    ids = list(by_id(rows))
    if output:
        output.mkdir(parents=True, exist_ok=True)
    for name, records in [("rounds", rows), ("comparisons", comparisons),
                          ("appearances", games), ("by-id", ids)]:
        buffer = io.StringIO()
        writer = csv.DictWriter(buffer, fieldnames=records[0], lineterminator="\n")
        writer.writeheader()
        writer.writerows(records)
        filename = f"{name}.csv"
        if output:
            (output / filename).write_text(buffer.getvalue(), encoding="utf8", newline="")
        else:
            saved = ARCHIVE / f"through-{numbers[-1]}" / filename
            check(saved.read_text(encoding="utf8") == buffer.getvalue(), f"stale table {saved}")
    display(rows, comparisons)
    for size in (2, 3):
        for gate in GATES:
            group = [r for r in games if len(r["fixture"]) == size and r["gate"] == gate]
            print(size, "teams, gate", gate, "starts", len(group),
                  "first out", sum(r["first_out"] for r in group),
                  "led combat", sum(r["top_combat"] for r in group),
                  "bonuses", sum(r["bonus"] > 0 for r in group))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, help="write exact CSV tables")
    args = parser.parse_args()
    if not args.out:
        audit([1, 2, 3], None)
    audit(list(range(1, 7)), args.out)
