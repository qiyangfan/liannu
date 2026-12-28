import importlib.util
import unittest
from pathlib import Path
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location(
    "bench_regression", Path(__file__).with_name("bench_regression.py")
)
bench_regression = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bench_regression)


class BenchRegressionTest(unittest.TestCase):
    def test_missing_candidate_benchmarks_fail_comparison(self):
        baseline = {
            "bench/a": (100, 90, 110),
            "bench/b": (200, 180, 220),
        }
        candidate = {"bench/a": (100, 90, 110)}

        with patch.object(bench_regression, "load", side_effect=[baseline, candidate]):
            self.assertEqual(2, bench_regression.main("good", "candidate"))


if __name__ == "__main__":
    unittest.main()
