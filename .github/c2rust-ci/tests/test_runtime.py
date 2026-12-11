"""Regression controls for the host's runtime verdicts. KERNEL_SOURCE selects the pin."""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

CI = Path(__file__).resolve().parents[1]
LINUX = Path(os.environ.get("KERNEL_SOURCE", CI.parents[1]))
KTAP = """KTAP version 1
1..1
    KTAP version 1
    # Subtest: example
    1..1
        KTAP version 1
        # Subtest: vector
        1..2
        ok 1 a
        ok 2 b
    ok 1 vector
ok 1 example
"""
RESTART = "reboot: Restarting system\n"


def invoke(script, *args):
    return subprocess.run([sys.executable, "-B", CI / script, *args],
                          text=True, capture_output=True)


def guest_transcript():
    lines = ["SYSCTL_KSELFTEST_BEGIN", "Checking production write strict setting ... OK"]
    for case in range(1, 13):
        for run in range({5: 3, 6: 50}.get(case, 1)):
            lines.append(f"Running test: sysctl_test_{case:04d} - run #{run}")
        if case == 7:
            lines.append("Testing if /proc/sys/debug/test_sysctl/boot_int is set to 1 ... OK")
        if case == 8:
            lines.append("Testing if /proc/sys/debug/test_sysctl/match_int is matched in kernel ... OK")
    return "\n".join([*lines, "SYSCTL_KSELFTEST_EXIT=0", RESTART])


class RuntimeTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.log = self.root / "guest.log"
        self.report = self.root / "guest.json"

    def verify_kunit(self, text, *args):
        if not (LINUX / "tools/testing/kunit/kunit_parser.py").is_file():
            self.skipTest("KERNEL_SOURCE must contain the pinned KUnit parser")
        self.log.write_text(text)
        return invoke("verify-kunit.py", self.log, "--linux", LINUX, "--output", self.report, *args)

    def test_pinned_oracle_requires_requested_nested_suite_count_and_normal_reboot(self):
        prefixed = "".join("[    0.000100][    T1] " + line for line in
                           (KTAP + RESTART).splitlines(keepends=True))
        good = self.verify_kunit(prefixed, "--filter", "example", "--expected", "2")
        self.assertEqual(good.returncode, 0, good.stderr)
        result = json.loads(self.report.read_text())
        self.assertEqual(result["counts"]["passed"], 2)
        self.assertIn(["example", "vector", "b"], [row["path"] for row in result["results"]])
        for bad in (KTAP, RESTART + KTAP, KTAP + "Kernel panic - not syncing: failure\n" + RESTART,
                    KTAP.replace("ok 1 example", "Oops: unrelated fault\nok 1 example") + RESTART,
                    KTAP + RESTART + "Oops: terminal fault\n", KTAP.replace("example", "other") + RESTART,
                    KTAP.replace("ok 2 b", "not ok 2 b") + RESTART, KTAP.replace("ok 2 b", "ok 2 b # SKIP why") + RESTART,
                    KTAP + "not ok 2 extra\n" + RESTART):
            with self.subTest(bad=bad):
                run = self.verify_kunit(bad, "--filter", "example", "--expected", "2")
                self.assertNotEqual(run.returncode, 0)
                self.assertEqual(json.loads(self.report.read_text())["status"], "failed")

    def test_unfiltered_inventory_and_skip_reason_parity(self):
        skipped = KTAP.replace("ok 2 b", "ok 2 b # SKIP optional")
        first = self.verify_kunit(skipped + RESTART)
        self.assertEqual(first.returncode, 0, first.stderr)
        baseline = self.root / "native.json"
        shutil.copyfile(self.report, baseline)
        self.assertNotEqual(self.verify_kunit(KTAP.replace("2 b", "2 c") + RESTART,
                                             "--baseline", baseline).returncode, 0)
        self.assertEqual(self.verify_kunit(skipped.replace("optional", "different") + RESTART,
                                           "--baseline", baseline).returncode, 0)
        self.assertNotEqual(invoke("compare-original-ktap.py", baseline, self.report).returncode, 0)

    def test_parity_keeps_original_skip_result(self):
        skipped = KTAP.replace("ok 2 b", "ok 2 b # SKIP optional")
        self.assertEqual(self.verify_kunit(skipped + RESTART).returncode, 0)
        first = self.root / "first.json"
        shutil.copyfile(self.report, first)
        other = skipped.replace("ok 2 b # SKIP", "not ok 2 b # SKIP")
        self.assertEqual(self.verify_kunit(other + RESTART).returncode, 0)
        self.assertNotEqual(invoke("compare-original-ktap.py", first, self.report).returncode, 0)

    def test_original_prefixed_logs_compare_with_the_pinned_parser(self):
        fixtures = LINUX / "tools/testing/kunit/test_data"
        if not fixtures.is_dir():
            self.skipTest("requires Linux's KUnit test data")
        for name in ("test_config_printk_time", "test_multiple_prefixes",
                     "test_output_with_prefix_isolated_correctly"):
            sample = fixtures / f"{name}.log"
            for opts in ([], ["--linux", LINUX]):
                with self.subTest(sample=name, opts=opts):
                    result = invoke("compare-original-ktap.py", sample, sample, *opts)
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertIn("Matched 13", result.stdout)

    def test_two_log_compatibility_and_prefix(self):
        self.log.write_text(KTAP)
        other = self.root / "other.ktap"
        prefixed = "".join("[    0.1] " + line for line in KTAP.splitlines(keepends=True))
        other.write_text(prefixed)
        self.assertEqual(invoke("compare-original-ktap.py", self.log, other).returncode, 0)
        other.write_text(prefixed.replace("ok 2 b", "not ok 2 b"))
        self.assertNotEqual(invoke("compare-original-ktap.py", self.log, other).returncode, 0)

    def test_guest_output_checks_observation_and_order(self):
        good = guest_transcript()
        self.log.write_text(good)
        self.assertEqual(invoke("sysctl_guest.py", "verify", self.log).returncode, 0)
        exit_line = "SYSCTL_KSELFTEST_EXIT=0"
        for bad in (good.replace("matched in kernel ... OK", "matched in kernel ... [: -ne: unary operator expected\nOK"),
                    good.replace(" ... OK\nRunning test: sysctl_test_0009", " ... FAIL\nRunning test: sysctl_test_0009"),
                    good.replace(exit_line, "clocksource: fixture SKIPPING\n" + exit_line),
                    exit_line + "\n" + good.replace(exit_line, ""),
                    good.replace("Checking production write strict setting ... OK\n", "") +
                    "Checking production write strict setting ... OK\n",
                    good.replace(RESTART, ""), good.replace("run #49", "run #48")):
            with self.subTest(bad=bad):
                self.log.write_text(bad)
                self.assertNotEqual(invoke("sysctl_guest.py", "verify", self.log).returncode, 0)

    @unittest.skipUnless(shutil.which("pwsh"), "requires PowerShell")
    def test_guest_runner_preserves_both_outcomes_after_native_timeout(self):
        # The builder and QEMU stand-ins isolate the PowerShell phase boundary.
        # The original verifier still runs against the second guest's transcript.
        tools = self.root / "tools"
        tools.mkdir()
        python = tools / "python3"
        python.write_text("#!/bin/sh\nif [ \"$2\" = build ]; then touch \"$4\"; exit 0; fi\n"
                          'exec "$TEST_PYTHON" "$@"\n')
        python.chmod(0o755)
        qemu = tools / "qemu"
        qemu.write_text('#!/bin/sh\ncase "$*" in *native.bzImage*) exit 124;; esac\ncat "$TEST_LOG"\n')
        qemu.chmod(0o755)
        self.log.write_text(guest_transcript())
        env = dict(os.environ, PATH=f"{tools}:{os.environ['PATH']}", TEST_PYTHON=sys.executable,
                   TEST_LOG=str(self.log), QEMU_BIN=str(qemu))
        result = subprocess.run(["pwsh", "-NoProfile", "-File", CI / "Run-OriginalSysctl.ps1",
                                 "-LinuxSource", self.root, "-Evidence", self.root], env=env,
                                text=True, capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        facts = json.loads((self.root / "sysctl-guests.json").read_text())
        self.assertEqual(facts["native"]["qemu_exit"], 124)
        self.assertEqual(facts["native"]["status"], "failed")
        self.assertEqual(facts["mixed"]["status"], "passed")
        self.assertEqual(facts["mixed"]["verify_exit"], 0)

    @unittest.skipUnless(shutil.which("cpio"), "requires GNU cpio")
    def test_archive_has_reproducible_metadata(self):
        spec = importlib.util.spec_from_file_location("guest", CI / "sysctl_guest.py")
        guest = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(guest)
        archives = []
        for i in (0, 1):
            root = self.root / str(i)
            root.mkdir()
            (root / "bin").mkdir()
            script = root / "bin/script"
            script.write_bytes(b"fixture")
            script.chmod(0o755)
            (root / "link").symlink_to("/bin/script")
            os.utime(script, (100 + i, 100 + i))
            archive = self.root / f"{i}.gz"
            guest.write_archive(root, archive)
            archives.append(archive.read_bytes())
        self.assertEqual(archives[0], archives[1])


if __name__ == "__main__":
    unittest.main()
