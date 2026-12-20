"""A previous checkout's dashboard must never stand in for the current sources."""
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

import coverage


class ReportTests(unittest.TestCase):
    def test_missing_report_points_to_generation_command(self):
        with TemporaryDirectory() as temp, self.assertRaisesRegex(ValueError, "make coverage"):
            coverage.read_report(Path(temp), "before")

    def test_changed_sources_invalidate_results(self):
        with TemporaryDirectory() as temp:
            (Path(temp) / "summary.json").write_text(json.dumps({"sources": "previous"}))
            with self.assertRaisesRegex(ValueError, "predates"):
                coverage.read_report(Path(temp), "current")

    def test_terminal_output_includes_missed_lines_and_crap(self):
        line = {"covered": 90, "count": 100, "percent": 90}
        totals = dict(lines=line, regions=line, branches=line, functions=line)
        text = StringIO()
        with redirect_stdout(text):
            coverage.summarize(totals, dict(maxCrapLineProxy=7.25, maxComplexity=7, complexityLimit=15, analyzedFunctions=120))
        self.assertRegex(text.getvalue(), r"Lines\s+90\s+100\s+10\s+90.00%")
        self.assertIn("Max CRAP 7.25", text.getvalue())
