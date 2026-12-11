import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


CI = Path(__file__).resolve().parents[1]


class EvidenceTests(unittest.TestCase):
    def run_evidence(self, *args):
        return subprocess.run([sys.executable, "-B", CI / "collect-evidence.py", *args],
                              text=True, capture_output=True)

    def test_rust_diagnostics_keep_codes_and_source_spans(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory)
            raw = p / "rustc.jsonl"
            raw.write_text(json.dumps({
                "$message_type": "diagnostic", "level": "warning",
                "code": {"code": "improper_ctypes"},
                "message": "FFI declaration requires review",
                "spans": [{"file_name": "src/example.rs", "line_start": 3,
                           "column_start": 5, "is_primary": True}],
                "rendered": "warning: FFI declaration requires review\n",
            }) + "\n" + json.dumps({"$message_type": "artifact", "artifact": "translated.o"}) + "\n")
            run = self.run_evidence("rustc", raw, p / "result.json", p / "rustc.log")
            self.assertEqual(run.returncode, 0, run.stderr)
            report = json.loads((p / "result.json").read_text())
            self.assertEqual(report["warning_count"], 1)
            self.assertEqual(report["review_count"], 1)
            self.assertEqual(report["diagnostics"][0]["primary_spans"][0]["line"], 3)
            self.assertIn("warning: FFI declaration", (p / "rustc.log").read_text())

    def test_trace_distinguishes_entry_addresses_and_unseen_symbols(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory)
            table = p / "ranges.json"
            table.write_text(json.dumps([{"symbol": "first", "start": "0xffffffff81000000", "size": 8},
                                         {"symbol": "second", "start": "0xffffffff81000100", "size": 8}]))
            trace = p / "instructions.log"
            trace.write_text("0xffffffff81000000:  48 89 f8     movq %rdi, %rax\n"
                             "0xffffffff81000003:  c4 e2 f3 f6 c1     mulxq %rcx, %rcx, %rax\n"
                             "0xffffffff81000003:  c4 e2 f3 f6 c1     mulxq %rcx, %rcx, %rax\n")
            run = self.run_evidence("instructions", table, trace, p / "result.json")
            self.assertEqual(run.returncode, 0, run.stderr)
            first, second = json.loads((p / "result.json").read_text())["symbols"]
            self.assertEqual((first["unique_addresses"], first["entry_seen"], first["mulx"]), (2, True, 1))
            self.assertEqual((second["unique_addresses"], second["entry_seen"]), (0, False))

            trace.write_text("IN: \n0xffffffff81000000:  \nOBJD-T: 4889f8c4e2f3f6c1\n")
            run = self.run_evidence("instructions", table, trace, p / "result.json")
            self.assertEqual(run.returncode, 0, run.stderr)
            report = json.loads((p / "result.json").read_text())
            self.assertEqual(report["trace_format"], "qemu-raw-blocks")
            first = report["symbols"][0]
            self.assertEqual((first["unique_addresses"], first["entry_seen"], first["mulx"]), (2, True, 1))

    def test_missing_and_duplicate_compile_commands_fail(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory)
            row = {"directory": directory, "file": "src.c", "arguments": ["clang", "-c", "src.c"]}
            db = p / "db.json"
            for entries in ([], [row, row]):
                db.write_text(json.dumps(entries))
                run = self.run_evidence("compile-command", db, str(p / "src.c"), p / "selected.json")
                self.assertNotEqual(run.returncode, 0)
            db.write_text(json.dumps([row]))
            run = self.run_evidence("compile-command", db, str(p / "src.c"), p / "selected.json")
            self.assertEqual(run.returncode, 0, run.stderr)
            self.assertEqual(json.loads((p / "selected.json").read_text()), [row])

    def test_extracts_the_specific_thin_archive_member_from_the_link_command(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory)
            member = p / "lib" / "example.o"
            member.parent.mkdir()
            member.write_bytes(b"selected object")
            other = p / "arch" / "example.o"
            other.parent.mkdir()
            other.write_bytes(b"different object")
            subprocess.run(["ar", "cDPrST", "vmlinux.a", "arch/example.o", "lib/example.o"], cwd=p, check=True)
            command = p / ".vmlinux.o.cmd"
            command.write_text("savedcmd_vmlinux.o := ld -r -o vmlinux.o --whole-archive vmlinux.a\n")
            run = self.run_evidence("archive-input", command, "lib/example.o", member, p / "selected.json")
            self.assertEqual(run.returncode, 0, run.stderr)
            self.assertTrue(json.loads((p / "selected.json").read_text())["matches_staged_object"])
            run = self.run_evidence("archive-input", command, "lib/example.o", other, p / "different.json")
            self.assertNotEqual(run.returncode, 0)
            self.assertFalse(json.loads((p / "different.json").read_text())["matches_staged_object"])

    def test_selects_current_cargo_artifact_paths(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory)
            artifacts = p / "cargo.jsonl"
            paths = [p / "c2rust", p / "c2rust-transpile", p / "build" / "macro.so"]
            paths[2].parent.mkdir()
            for entry in paths:
                entry.touch()
            rows = [
                {"reason": "compiler-artifact", "target": {"name": name, "kind": ["bin"]},
                 "executable": str(file), "filenames": [str(file)]}
                for name, file in zip(("c2rust", "c2rust-transpile"), paths)
            ]
            rows.append({"reason": "compiler-artifact",
                         "target": {"name": "c2rust_bitfields_derive", "kind": ["proc-macro"]},
                         "executable": None, "filenames": [str(paths[2])]})
            artifacts.write_text("   Compiling some-crate\n" + "\n".join(map(json.dumps, rows)) + "\n")
            run = self.run_evidence("cargo-artifacts", artifacts, p / "selected.json")
            self.assertEqual(run.returncode, 0, run.stderr)
            self.assertEqual(json.loads((p / "selected.json").read_text())["bitfields_proc_macro"], str(paths[2]))

    def test_shared_pin_pack_supplies_missing_git_metadata_offline(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory)
            source, worker = p / "source", p / "worker"
            source.mkdir()

            def git(repo, *args):
                return subprocess.check_output(["git", "-C", repo, *args], text=True, stderr=subprocess.PIPE).strip()

            def commit(message):
                git(source, "-c", "user.name=CI fixture", "-c", "user.email=ci@example.invalid", "commit", "-qm", message)

            git(source, "init", "-q")
            (source / "program.c").write_text("int reference(void) { return 1; }\n")
            git(source, "add", "program.c")
            commit("pinned source")
            pin = git(source, "rev-parse", "HEAD")
            (source / "coverage.json").write_text("{}\n")
            git(source, "add", "coverage.json")
            commit("add CI")
            git(p, "clone", "--depth=1", source.as_uri(), str(worker))
            with self.assertRaises(subprocess.CalledProcessError):
                git(worker, "cat-file", "-e", pin + "^{commit}")
            pack = p / "pin.pack"
            export = self.run_evidence("export-pin", source, pin, pack)
            self.assertEqual(export.returncode, 0, export.stderr)
            restore = self.run_evidence("import-pin", worker, pin, pack)
            self.assertEqual(restore.returncode, 0, restore.stderr)
            self.assertEqual(git(worker, "diff", "--name-only", pin, "HEAD"), "coverage.json")


if __name__ == "__main__":
    unittest.main()
