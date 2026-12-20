#!/usr/bin/env python3
"""Report LCOV line coverage with exact comparisons against per-layer floors."""
import argparse
import collections
from pathlib import Path

LAYERS = ("core", "infra", "desktop")


def measure(report):
    totals = collections.defaultdict(lambda: [0, 0])
    misses = collections.defaultdict(list)
    filename = None
    for line in report:
        if line.startswith("SF:"):
            filename = Path(line[3:].rstrip())
            layer = next((part for part in LAYERS if f"/{part}/src/" in "/" + filename.as_posix()), "other")
            found = covered = None
        elif filename and line.startswith("LF:"):
            found = int(line[3:])
        elif filename and line.startswith("LH:"):
            covered = int(line[3:])
        elif filename and line.rstrip() == "end_of_record":
            if found is None or covered is None or not 0 <= covered <= found:
                raise ValueError(f"Contagens de linhas inválidas: {filename}")
            for section in (layer, "workspace"):
                totals[section][0] += covered
                totals[section][1] += found
            misses[layer].append((found - covered, filename))
            filename = None
    if filename:
        raise ValueError("Registro LCOV incompleto.")
    return totals, misses


def limits():
    path = Path(__file__).with_name("coverage-limits.tsv")
    for line in path.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            layer, minimum, objective, gate = line.split()
            yield layer, int(minimum), int(objective), int(gate)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lcov", type=Path)
    parser.add_argument("--strict", action="store_true", help="apply the new minimums")
    parser.add_argument("--hotspots", type=int, default=0, help="show N files with most uncovered lines per layer")
    args = parser.parse_args()
    with args.lcov.open() as report:
        totals, misses = measure(report)
    fail = False
    for layer, minimum, objective, gate in limits():
        covered, found = totals[layer]
        if not covered or not found:
            print(f"{layer} sem evidência de execução")
            fail = True
            continue
        meets = 100 * covered >= minimum * found
        print(f"{layer} {covered}/{found} {100 * covered / found:.2f}% "
              f"mínimo {minimum}% objetivo {objective}% {'atingido' if meets else 'abaixo'}")
        fail |= 100 * covered < (minimum if args.strict else gate) * found
        for count, path in sorted(misses[layer], reverse=True)[:args.hotspots]:
            print(f"  {count:4} {path}")
    return int(fail)


if __name__ == "__main__":
    raise SystemExit(main())
