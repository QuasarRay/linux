import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


CI = Path(__file__).resolve().parents[1]


class ReportingTests(unittest.TestCase):
    def command(self, *args):
        return subprocess.run([sys.executable, "-B", CI / "report-ci.py", *args],
                              text=True, capture_output=True)

    def test_partial_run_writes_a_failed_receipt(self):
        with tempfile.TemporaryDirectory() as root:
            path = Path(root)
            trace = {"schema": 1, "trace_id": "unit-test", "kind": "profile", "name": "gcd",
                     "status": "passed", "context": {}}
            (path / "result.json").write_text(json.dumps(trace))
            receipt = path / "receipt" / "result.json"
            run = self.command("finalize", "profile", "gcd", path, receipt)
            self.assertNotEqual(run.returncode, 0)
            self.assertEqual(json.loads(receipt.read_text())["status"], "incomplete")
            self.assertTrue((path / "summary.md").is_file())

    def test_aggregate_requires_each_receipt_for_the_compiler_and_checkout(self):
        with tempfile.TemporaryDirectory() as root:
            path = Path(root)
            catalog = path / "profiles.json"
            catalog.write_text(json.dumps([{"id": "gcd"}, {"id": "sysctl"}]))
            receipts = path / "receipts"
            receipts.mkdir()
            for kind, name in (("compiler", "compiler"), ("profile", "gcd"), ("profile", "sysctl")):
                context = {"checkout_sha": "test-sha", "sha": "test-sha", "run_id": "55", "run_attempt": "1",
                           "compiler_sha256": "candidate-hash", "rust_version": "1.100.1"}
                sub = receipts / name
                sub.mkdir()
                (sub / "result.json").write_text(json.dumps({
                    "schema": 1, "kind": kind, "name": name, "status": "passed", "context": context,
                    "complete": True, "trace_id": name,
                }))
            args = ("aggregate", catalog, receipts, path / "aggregate", "--checkout", "test-sha",
                    "--run-id", "55", "--compiler", "success", "--profiles", "success")
            run = self.command(*args)
            self.assertEqual(run.returncode, 0, run.stderr)
            newer = receipts / "gcd-attempt-2"
            newer.mkdir()
            receipt = json.loads((receipts / "gcd" / "result.json").read_text())
            receipt["context"]["run_attempt"] = "2"
            receipt["context"]["rust_version"] = "1.99.0"
            (newer / "result.json").write_text(json.dumps(receipt))
            run = self.command(*args)
            self.assertNotEqual(run.returncode, 0)
            self.assertEqual(json.loads((path / "aggregate/result.json").read_text())["statuses"]["gcd"], "identity mismatch")
            (receipts / "sysctl" / "result.json").unlink()
            run = self.command(*args)
            self.assertNotEqual(run.returncode, 0)
            self.assertEqual(json.loads((path / "aggregate/result.json").read_text())["missing"], ["sysctl"])


if __name__ == "__main__":
    unittest.main()
