"""Measure valid hostile hits on armed units while all three teams contend."""
import argparse
import csv
from pathlib import Path
from statistics import median

from preseason import check, GATES
from preseason_audit import ARCHIVE, BUILD, read_pass


def opening(hits, gate, cutoff):
    # Exclude the elimination tick, including any simultaneous last hits.
    attacks = [(tick, source) for tick, source, target, armed in hits
               if target == gate and armed and tick < cutoff]
    first = {g: min((t for t, src in attacks if src == g), default="") for g in GATES}
    times = sorted(t for t in first.values() if t != "")
    return dict(first=times[0] if times else "", second=times[1] if len(times) == 2 else "",
                sources=len(times), hits=len(attacks),
                **{f"from_{g}": first[g] for g in GATES})


def extract(folder):
    for number in range(1, 7):
        fixtures, rounds = read_pass(number)
        for code, games in rounds.items():
            if len(code) != 3:
                continue
            row = fixtures[code]
            for game in games:
                assignment = "".join(map(str, game.gates))
                path = folder / f"pressure-{number}" / f"{code}-{assignment}.txt"
                header, *lines = path.read_text().splitlines()
                check(header == f"{BUILD},{game.ticks},{game.state}", str(path))
                hits = [tuple(map(int, line.split(","))) for line in lines]
                cut = min(game.eliminations.values())
                for i, gate in enumerate(game.gates):
                    yield dict(seed=row.seed, fixture=code, assignment=assignment, hash=game.state,
                               gate=gate, team=row.ids[i], first_elimination=cut,
                               **opening(hits, gate, cut))


def summarize(rows):
    for gate in GATES:
        group = [r for r in rows if int(r["gate"]) == gate]
        received = [int(r["first"]) for r in group if r["first"] != ""]
        print("Gate", gate, "hit before first exit", len(received),
              "median first hit tick when hit", median(received),
              "hit by both", sum(int(r["sources"]) == 2 for r in group),
              "median hits", median(int(r["hits"]) for r in group))


def verify(rows):
    # Regroup by match rather than trusting file order.
    by_key = {(int(r["seed"]), r["fixture"], r["assignment"], int(r["gate"])): r for r in rows}
    check(len(rows) == len(by_key) == 432, "coverage")
    for number in range(1, 7):
        fixtures, rounds = read_pass(number)
        for code, games in rounds.items():
            if len(code) != 3:
                continue
            for game in games:
                assignment = "".join(map(str, game.gates))
                for i, gate in enumerate(game.gates):
                    row = by_key[fixtures[code].seed, code, assignment, gate]
                    check(row["hash"] == game.state and row["team"] == fixtures[code].ids[i],
                          "identity")
                    check(int(row["first_elimination"]) == min(game.eliminations.values()), "exit")
                    times = sorted(int(row[f"from_{g}"]) for g in GATES if row[f"from_{g}"] != "")
                    check(row[f"from_{gate}"] == "" and len(times) == int(row["sources"]), "sources")
                    check(int(row["hits"]) >= len(times) and
                          all(0 <= t < int(row["first_elimination"]) for t in times), "cutoff")
                    check([row["first"], row["second"]] == [str(t) for t in times] +
                          [""] * (2 - len(times)), "order")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--extract", type=Path, help="root of saved gate_pressure outputs")
    args = parser.parse_args()
    path = ARCHIVE / "through-6" / "opening.csv"
    if args.extract:
        data = list(extract(args.extract))
        verify(data)
        with path.open("w", newline="", encoding="utf8") as f:
            writer = csv.DictWriter(f, fieldnames=data[0], lineterminator="\n")
            writer.writeheader()
            writer.writerows(data)
    with path.open(encoding="utf8", newline="") as f:
        data = list(csv.DictReader(f))
    verify(data)
    summarize(data)
