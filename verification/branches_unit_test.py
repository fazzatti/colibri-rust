"""Ensure async bodies and per-instance source coordinates stay in the gate."""
import unittest
from pathlib import Path
from branches import ROOT, inspect


FILE = Path("sample.rs")


def report():
    file = str(ROOT / FILE)
    return dict(
        totals={"branches": {"count": 2, "covered": 2}},
        functions=[dict(filenames=[file], regions=[[1, 2, 3, 4, 1, 0, 0, 0]]),
                   dict(filenames=[file], regions=[])],
        files=[dict(filename=file, branches=[[5, 2, 5, 4, 1, 2, 0, 0, 4]])]
    )


class BranchTests(unittest.TestCase):
    def test_accepts_a_branch_without_an_enclosing_function_region(self):
        self.assertEqual(inspect(report(), {FILE}), dict(regions=1, branchOutcomes=2))

    def test_rejects_unexecuted_async_outcome_despite_full_summary(self):
        sample = report()
        sample["files"][0]["branches"].append([6, 2, 6, 7, 1, 0, 0, 0, 4])
        with self.assertRaisesRegex(ValueError, r"sample.rs:6:2 true=1 false=0"):
            inspect(sample, {FILE})

    def test_merges_repeated_codegen_instances_at_identical_coordinates(self):
        sample = report()
        sample["files"][0]["branches"].extend([
            [7, 2, 7, 3, 1, 0, 0, 0, 4],
            [7, 2, 7, 3, 0, 1, 0, 0, 4],
        ])
        self.assertEqual(inspect(sample, {FILE})["branchOutcomes"], 4)

    def test_overlapping_spans_with_distinct_ends_stay_separate(self):
        sample = report()
        sample["files"][0]["branches"].append([5, 2, 5, 7, 0, 1, 0, 0, 4])
        with self.assertRaisesRegex(ValueError, r"sample.rs:5:2"):
            inspect(sample, {FILE})

    def test_missed_region_is_fatal_even_without_branch_instrumentation(self):
        sample = report()
        sample["functions"][0]["regions"][0][4] = 0
        with self.assertRaisesRegex(ValueError, "unexecuted region"):
            inspect(sample, {FILE}, branches=False)

    def test_empty_branch_table_is_rejected(self):
        sample = report()
        sample["files"][0]["branches"].clear()
        with self.assertRaisesRegex(ValueError, "empty"):
            inspect(sample, {FILE})

    def test_incomplete_llvm_totals_are_rejected(self):
        sample = report()
        sample["totals"]["branches"]["covered"] = 1
        with self.assertRaisesRegex(ValueError, "summary"):
            inspect(sample, {FILE})


if __name__ == "__main__":
    unittest.main()
