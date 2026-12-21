#!/usr/bin/env python3
"""Report LCOV line coverage with exact comparisons against per-layer floors."""
import argparse
import collections
import sys
from pathlib import Path

LAYERS = ("core", "infra", "desktop")
Coverage = collections.namedtuple("Coverage", "found covered lines")


def line_counts(report):
    files = {}
    filename = None
    for line in report:
        if line.startswith("SF:"):
            if filename is not None:
                raise ValueError(f"Registro LCOV incompleto: {filename}")
            filename = Path(line[3:].rstrip())
            if filename in files:
                raise ValueError(f"Arquivo repetido no LCOV: {filename}")
            lines = {}
            found = covered = None
        elif filename and line.startswith("DA:"):
            number, count, *_ = line[3:].split(",")
            lines[int(number)] = int(count) > 0
        elif filename and line.startswith("LF:"):
            found = int(line[3:])
        elif filename and line.startswith("LH:"):
            covered = int(line[3:])
        elif filename and line.rstrip() == "end_of_record":
            if found is None or covered is None or not 0 <= covered <= found or (found and not lines):
                raise ValueError(f"Contagens de linhas inválidas: {filename}")
            files[filename] = Coverage(found, covered, lines)
            filename = None
    if filename:
        raise ValueError("Registro LCOV incompleto.")
    return files


def layer_of(filename):
    path = "/" + filename.as_posix()
    return next((part for part in LAYERS if f"/{part}/src/" in path), "other")


def include_box_journey(files, journey):
    if not any(observed.covered for observed in journey.values()):
        raise ValueError("Jornada Distrobox sem dados de cobertura.")
    for filename, observed in journey.items():
        production = files.get(filename)
        if (layer_of(filename) != "desktop" or production is None
                or observed.lines.keys() - production.lines.keys()):
            raise ValueError(f"Linhas da jornada não correspondem ao Desktop: {filename}")
        additional = sum(hit and not production.lines[number] for number, hit in observed.lines.items())
        covered = production.covered + additional
        if covered > production.found:
            raise ValueError(f"Cobertura consolidada inválida: {filename}")
        files[filename] = Coverage(production.found, covered, production.lines)


def measure(files):
    totals = collections.defaultdict(lambda: [0, 0])
    misses = collections.defaultdict(list)
    for filename, (found, covered, _) in files.items():
        layer = layer_of(filename)
        for section in (layer, "workspace"):
            totals[section][0] += covered
            totals[section][1] += found
        misses[layer].append((found - covered, filename))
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
    parser.add_argument("--box-desktop-lcov", type=Path, help="include Desktop lines from the isolated Distrobox journey")
    parser.add_argument("--strict", action="store_true", help="apply the new minimums")
    parser.add_argument("--hotspots", type=int, default=0, help="show N files with most uncovered lines per layer")
    args = parser.parse_args()
    with args.lcov.open() as report:
        files = line_counts(report)
    if args.box_desktop_lcov:
        with args.box_desktop_lcov.open() as report:
            include_box_journey(files, line_counts(report))
    totals, misses = measure(files)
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
    try:
        raise SystemExit(main())
    except (OSError, ValueError) as error:
        print(f"LCOV inválido: {error}", file=sys.stderr)
        raise SystemExit(2) from None
