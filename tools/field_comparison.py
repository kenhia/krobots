"""Compare matched diagnostic layouts to the 144 original trios, without playing."""
import argparse
import csv
from collections import Counter
from pathlib import Path

from gate_pressure import opening
from preseason import GATES, check, segment_seed
from preseason_audit import ARCHIVE, BUILD, read_pass

MODES = ("mirror", "open", "equal")
DEST = ARCHIVE / "through-6"


def matchups():
    for n in range(1, 7):
        fixtures, rounds = read_pass(n)
        for code, games in rounds.items():
            if len(code) == 3:
                for game in games:
                    assignment = "".join(map(str, game.gates))
                    yield n, fixtures[code], game, assignment


def extract(root):
    for n, fixture, game, assignment in matchups():
        for mode in MODES:
            name = f"{n}-{fixture.code}-{assignment}.txt"
            header, *lines = (root / mode / name).read_text().splitlines()
            status, label, build, ticks, state, bonus, *exits = header.split(",")
            check((status, label, build) == ("diagnostic", mode, BUILD), name)
            hits = [tuple(map(int, line.split(","))) for line in lines]
            cutoff = min((int(t) for t in exits if t), default=int(ticks))
            record = dict(mode=mode, seed=fixture.seed, fixture=fixture.code, assignment=assignment,
                          segment_seed=segment_seed(fixture.seed, game.gates),
                          ticks=ticks, hash=state, bonus_gate=bonus)
            for gate in GATES:
                record[f"out_{gate}"] = exits[gate-1]
                report = opening(hits, gate, cutoff)
                for src in GATES:
                    if src != gate:
                        record[f"hit_{src}_to_{gate}"] = report[f"from_{src}"]
            yield record


def compare(data):
    with (DEST / "opening.csv").open(newline="") as stream:
        original = {(r["seed"], r["fixture"], r["assignment"], int(r["gate"])): r
                    for r in csv.DictReader(stream)}
    summaries = Counter()
    for n, fixture, game, assignment in matchups():
        key = str(fixture.seed), fixture.code, assignment
        timings = {(src, g): original[(*key, g)][f"from_{src}"]
                   for g in GATES for src in GATES if src != g}
        record(summaries, "original", n, game.eliminations,
               next((g for g, k in zip(game.gates, fixture.ids) if game.scores[k].bonus), 0), timings)
        for mode in MODES:
            row = next(data)
            check((row["mode"], row["seed"], row["fixture"], row["assignment"]) == (mode, *key),
                  "missing or reordered diagnostic")
            check(segment_seed(fixture.seed, game.gates) == row["segment_seed"], "wrong seed")
            out = {g: int(row[f"out_{g}"]) for g in GATES if row[f"out_{g}"]}
            bonus = int(row["bonus_gate"])
            check((set(GATES) - out.keys() == {bonus}) if len(out) == 2 else bonus == 0,
                  "bonus recipient")
            check(all(0 <= t < int(row["ticks"]) for t in out.values()), "exit tick")
            timings = {(src, g): row[f"hit_{src}_to_{g}"]
                       for g in GATES for src in GATES if src != g}
            cutoff = min(out.values(), default=int(row["ticks"]))
            check(all(0 <= int(t) < cutoff for t in timings.values() if t != ""), "timing")
            record(summaries, mode, n, out, bonus, timings)
    check(next(data, None) is None, "extra diagnostic")
    return summaries


def record(counts, label, n, out, bonus, timings):
    # Count a simultaneous opening between different pairs separately.
    times = [(int(t), min(a, b)*10 + max(a, b)) for (a, b), t in timings.items() if t != ""]
    first = min((t for t, _ in times), default=None)
    pairs = {pair for t, pair in times if t == first}
    for i in (0, n):
        counts[label, i, "pair", next(iter(pairs)) if len(pairs) == 1 else 0] += 1
        counts[label, i, "bonus", bonus] += 1
        for g in GATES:
            if g in out and out[g] == min(out.values()):
                counts[label, i, "first", g] += 1
            if all(timings[src, g] != "" for src in GATES if src != g):
                counts[label, i, "both", g] += 1


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--extract", type=Path, help="root of separately recorded diagnostic outputs")
    args = parser.parse_args()
    path = DEST / "diagnostics.csv"
    if args.extract:
        records = list(extract(args.extract))
        with path.open("w", newline="", encoding="utf8") as stream:
            writer = csv.DictWriter(stream, fieldnames=records[0], lineterminator="\n")
            writer.writeheader()
            writer.writerows(records)
    with path.open(newline="") as stream:
        totals = compare(csv.DictReader(stream))
    for label in ("original", *MODES):
        print(label)
        for field, keys in [("pair", (12, 13, 23, 0)), ("both", GATES), ("first", GATES),
                            ("bonus", (1, 2, 3, 0))]:
            print(field, [totals[label, 0, field, k] for k in keys])
        print("gate 3 bonuses by pass", [totals[label, i, "bonus", 3] for i in range(1, 7)])
