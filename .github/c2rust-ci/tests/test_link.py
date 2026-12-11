import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

CI = Path(__file__).resolve().parents[1]
FUNCTION = "verify-linked-elf-function.py"
DATA = "verify-linked-init-task.py"
EXPORT = "verify-exports.py"


class LinkVerification(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.work = Path(temp.name)

    def obj(self, name, source):
        subprocess.run(["as", "--64", "-o", name + ".o"], input=source + "\n",
                       text=True, cwd=self.work, check=True)

    def link(self, image, *objects):
        subprocess.run(["ld", "-e", "0", "-o", image, *objects],
                       cwd=self.work, check=True)

    def verify(self, tool, *args, success=True):
        result = subprocess.run([sys.executable, "-B", "-O", CI / tool, *args], cwd=self.work,
                                text=True, capture_output=True)
        self.assertEqual(result.returncode == 0, success, result.stdout + result.stderr)
        return result.stdout + result.stderr

    def functions(self, instruction=""):
        self.obj("calls", f""".section .special,"ax"
.byte 0x90
.global probe
.type probe, @function
probe: call red
{instruction}
ret
.size probe,.-probe""")
        self.obj("defs", '.section .helpers,"ax"\n.globl red, blue\nred: ret\nblue: ret')
        self.obj("gap", '.section .special,"ax"\n.fill 16,1,0x90')

    def test_address_change_in_shared_section_is_coincident(self):
        self.functions()
        self.link("native", "calls.o", "defs.o")
        self.link("mixed", "calls.o", "gap.o", "defs.o")
        self.verify(FUNCTION, "--json", "out", "calls.o", "calls.o", "native", "mixed", "probe")
        row = json.loads((self.work / "out").read_text())["symbols"][0]
        self.assertEqual(row["classification"], "coincident-normalized-body")
        self.assertEqual(row["mixed"]["relocations"][0]["status"], "checked")

    def test_changed_call_operand_rejected(self):
        self.functions()
        self.link("native", "calls.o", "defs.o")
        self.obj("other", '.section .special,"ax"\n.byte 0x90\n.global probe\n.type probe,@function\nprobe: call blue\nret\n.size probe,.-probe')
        self.link("mixed", "other.o", "defs.o")
        self.assertIn("operand", self.verify(FUNCTION, "calls.o", "calls.o", "native", "mixed",
                                             "probe", success=False))

    def test_changed_unmasked_byte_rejected(self):
        self.functions()
        self.link("native", "calls.o", "defs.o")
        self.functions("nop")
        self.link("mixed", "calls.o", "defs.o")
        self.assertIn("size", self.verify(FUNCTION, "calls.o", "calls.o", "native", "mixed",
                                         "probe", success=False))

    def data(self, name, target):
        self.obj(name, f""".data
.globl init_task,init_task_exec_state
.type init_task,@object
init_task: .quad __top_init_kernel_stack, {target}
.size init_task,.-init_task
.type init_task_exec_state,@object
init_task_exec_state: .quad red
.size init_task_exec_state,.-init_task_exec_state""")

    def test_nonstack_target_and_addend(self):
        self.obj("defs", ".data\n.globl red,blue,__top_init_kernel_stack\nred: .quad 10\nblue: .quad 11\n__top_init_kernel_stack: .quad 12")
        self.data("c", "red+1")
        self.link("native", "c.o", "defs.o")
        for target in ["red+1", "blue+1", "red+2"]:
            with self.subTest(target=target):
                self.data("r", target)
                self.link("mixed", "r.o", "defs.o")
                self.verify(DATA, "--json", "out", "c.o", "r.o", "native", "mixed",
                            success=target == "red+1")

    def test_exports_empty_present_malformed_and_required(self):
        self.functions()
        self.verify(EXPORT, "--objects", "calls.o", "defs.o")
        self.verify(EXPORT, "--objects", "missing.o", "defs.o", success=False)
        self.verify(EXPORT, "--objects", "calls.o", "defs.o", "--require", "foo", success=False)
        self.obj("exp", '.text\n.globl foo\nfoo: ret\n.section .export_symbol,"a"\n.asciz "GPL",""\n.balign 8\n.quad foo')
        self.verify(EXPORT, "--objects", "exp.o", "exp.o", "--require", "foo")
        self.verify(EXPORT, "--objects", "exp.o", "defs.o", success=False)
        self.obj("bad", '.section .export_symbol,"a"\n.byte 1')
        self.verify(EXPORT, "--objects", "bad.o", "bad.o", success=False)


if __name__ == "__main__":
    unittest.main()
