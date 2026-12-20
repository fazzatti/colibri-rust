"""Check LLVM summary counts and all raw source locations, including async blocks."""

from collections import defaultdict
import json
from pathlib import Path
import sys

from inventory import ROOT, sources


def inspect(report, expected, *, branches=True):
    """Merge alternative codegen instances only at identical source ranges.

    LLVM summary totals do not include every async-trait branch. Its LCOV
    exporter can crash on functions that have branch records but no regions.
    Consume these records from the original LLVM JSON independently.
    """
    paths = {str((ROOT / name).resolve()): name for name in expected}
    regions = defaultdict(int)
    outcomes = defaultdict(lambda: [0, 0])
    for entry in report["functions"]:
        for start, col, end, stop, hits, index, _, kind in entry["regions"]:
            path = entry["filenames"][index]
            if kind == 0 and path in paths:
                regions[paths[path], start, col, end, stop] += hits
    if branches:
        for item in report["files"]:
            name = paths[item["filename"]]
            for start, col, end, stop, yes, no, *_ in item["branches"]:
                counts = outcomes[name, start, col, end, stop]
                counts[0] += yes
                counts[1] += no
    if not regions or (branches and not outcomes):
        raise ValueError("empty raw source coverage")
    gaps = []
    for (path, line, column, _, _), hits in sorted(regions.items()):
        if not hits:
            gaps.append(f"{path}:{line}:{column} unexecuted region")
    for (path, line, column, _, _), (yes, no) in sorted(outcomes.items()):
        if not yes or not no:
            gaps.append(f"{path}:{line}:{column} true={yes} false={no}")
    if gaps:
        raise ValueError("missing source outcomes\n" + "\n".join(gaps))
    if branches:
        summary = report["totals"]["branches"]
        if not summary["count"] or summary["covered"] != summary["count"]:
            raise ValueError(f"Incomplete LLVM branch summary {summary}")
    return dict(regions=len(regions), branchOutcomes=2 * len(outcomes))


if __name__ == "__main__":
    [report] = json.loads(Path(sys.argv[1]).read_text())["data"]
    print("All raw source outcomes executed", inspect(report, sources()))
