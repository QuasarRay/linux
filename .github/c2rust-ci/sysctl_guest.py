"""Package an unchanged Linux sysctl selftest and check its guest result."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

def copy_binary(original, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(Path(original).resolve(strict=True), dest)
    dest.chmod(0o755)

def build(linux, archive, hash_path):
    with tempfile.TemporaryDirectory() as working:
        guest = Path(working)
        for directory in ("bin", "sbin", "usr/bin", "proc", "sys", "dev", "tmp",
                          "selftests/sysctl"):
            (guest / directory).mkdir(parents=True, exist_ok=True)
        busybox = Path(os.environ.get("BUSYBOX_BIN", "/bin/busybox"))
        if "Requesting program interpreter" in subprocess.check_output(
                ["readelf", "-l", busybox], text=True):
            raise SystemExit("Install busybox-static; guest init needs static BusyBox applets")
        copy_binary(busybox, guest / "bin/busybox")
        applets = set(subprocess.check_output([busybox, "--list"], text=True).splitlines())
        for applet in "sh mount echo reboot dmesg id grep date dirname basename mktemp rm cat sed wc which".split():
            if applet not in applets:
                raise SystemExit(f"BusyBox lacks required applet: {applet}")
            (guest / "bin" / applet).symlink_to("/bin/busybox")
        # The original script uses "#!/usr/bin/env bash".
        if "env" not in applets:
            raise SystemExit("BusyBox lacks env, required by the original script shebang")
        (guest / "usr/bin/env").symlink_to("/bin/busybox")
        for tool in ("bash", "perl", "awk", "getconf", "diff", "dd"):
            # Bash is copied only for the verified, unchanged upstream test's shebang.
            executable = shutil.which(tool)
            if not executable:
                raise SystemExit(f"Missing guest dependency: {tool}")
            copy_binary(executable, guest / "bin" / tool)
            elf = subprocess.check_output(["readelf", "-l", executable], text=True)
            interpreter = re.search(r"Requesting program interpreter: ([^\]]+)", elf)
            if interpreter:
                no_ld_override = {k: v for k, v in os.environ.items() if k != "LD_LIBRARY_PATH"}
                deps = subprocess.check_output(["ldd", executable], text=True, env=no_ld_override)
                if "not found" in deps:
                    raise SystemExit(f"Missing dependency for {tool}: {deps}")
                for library in {*re.findall(r"(?:^|\s)(/\S+)", deps, re.MULTILINE), interpreter[1]}:
                    copy_binary(library, guest / library.lstrip("/"))
        upstream = linux / "tools/testing/selftests/sysctl"
        for name in ("sysctl.sh", "config"):
            dst = guest / "selftests/sysctl" / name
            shutil.copyfile(upstream / name, dst)
            if dst.read_bytes() != (upstream / name).read_bytes():
                raise ValueError(f"Original selftest copy differs: {name}")
            dst.chmod(0o644)
        (guest / "selftests/sysctl/sysctl.sh").chmod(0o755)
        digest = hashlib.sha256((upstream / "sysctl.sh").read_bytes()).hexdigest()
        hash_path.write_text(f"{digest}  tools/testing/selftests/sysctl/sysctl.sh\n")
        subprocess.run(["cc", "-O2", "-Wall", "-Wextra", "-Werror", "-static",
                        Path(__file__).with_name("sysctl-init.c"), "-o", guest / "init"],
                       check=True)
        (guest / "init").chmod(0o755)
        write_archive(guest, archive)


def write_archive(guest, archive):
    entries = sorted(guest.rglob("*"))
    for entry in entries:
        if not entry.is_symlink() and entry.is_dir():
            entry.chmod(0o755)
        os.utime(entry, (0, 0), follow_symlinks=False)
    paths = b"".join(os.fsencode(str(entry.relative_to(guest))) + b"\0" for entry in entries)
    cpio = subprocess.run([os.environ.get("CPIO_BIN", "cpio"), "-o", "-0", "--format=newc",
                           "--reproducible", "--owner=0:0"], input=paths, stdout=subprocess.PIPE,
                          cwd=guest, check=True)
    archive.write_bytes(gzip.compress(cpio.stdout, mtime=0))


def verify(path):
    lines = path.read_text(errors="replace").splitlines()
    begin = [i for i, line in enumerate(lines) if line == "SYSCTL_KSELFTEST_BEGIN"]
    end = [i for i, line in enumerate(lines) if line.startswith("SYSCTL_KSELFTEST_EXIT=")]
    if len(begin) != 1 or len(end) != 1 or begin[0] >= end[0]:
        raise ValueError("Expected one ordered pair of sysctl guest test markers")
    if lines[end[0]] != "SYSCTL_KSELFTEST_EXIT=0":
        raise ValueError(f"Original sysctl selftest exited unsuccessfully: {lines[end[0]]}")
    restart = re.compile(r"^\s*(?:<\d+>)?(?:\[[^\]\n]+\]\s*)*reboot: Restarting system\s*$")
    restarts = [i for i, line in enumerate(lines) if restart.match(line)]
    if len(restarts) != 1 or restarts[0] <= end[0]:
        raise ValueError("Expected one normal guest restart after the sysctl test exit")
    if any(re.search(r"SYSCTL_(?:PRODUCTION_ENTRY|ORIGINAL_TEST_DRIVER)_MISSING|Oops:|BUG:|Kernel panic", line)
           for line in lines):
        raise ValueError("Guest reported a missing entry or kernel fault")

    expected = [(f"{case:04}", run) for case in range(1, 13)
                for run in range({5: 3, 6: 50}.get(case, 1))]
    observed = []
    observations = []
    current = None
    for line in lines[begin[0] + 1:end[0]]:
        if re.search(r"\bFAIL\b|SKIPPING|\[SKIP\]|Failed test,|not found|"
                     r"integer (?:expression )?expected|unary operator expected", line):
            raise ValueError(f"Original test reported error or skip: {line}")
        case = re.fullmatch(r"Running test: sysctl_test_(\d{4}) - run #(\d+)", line)
        if case:
            current = (case[1], int(case[2]))
            observed.append(current)
        elif current is None and line == "Checking production write strict setting ... OK":
            observations.append("writes_strict")
        elif current == ("0007", 0) and line == "Testing if /proc/sys/debug/test_sysctl/boot_int is set to 1 ... OK":
            observations.append("boot_int")
        elif current == ("0008", 0) and line == "Testing if /proc/sys/debug/test_sysctl/match_int is matched in kernel ... OK":
            observations.append("match_int")
    if observed != expected:
        raise ValueError(f"Original sysctl case/repetition mismatch: {len(observed)} observed, expected 63")
    if observations != ["writes_strict", "boot_int", "match_int"]:
        raise ValueError(f"Incomplete or duplicated original sysctl checks: {observations}")
    return {"case_count": 12, "repetitions": len(observed), "checks": observations,
            "guest_exit": 0, "normal_restart": True}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    cmd = parser.add_subparsers(dest="command", required=True)
    make = cmd.add_parser("build")
    for option in ("linux", "archive", "hash_path"):
        make.add_argument(option, type=Path)
    verify_cmd = cmd.add_parser("verify")
    verify_cmd.add_argument("log", type=Path)
    verify_cmd.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.command == "build":
        build(args.linux, args.archive, args.hash_path)
        return
    report = {"status": "failed", "log": str(args.log)}
    try:
        report.update(verify(args.log))
        report["status"] = "passed"
    except (OSError, ValueError) as error:
        report["error"] = str(error)
    if args.output:
        args.output.write_text(json.dumps(report, indent=2) + "\n")
    if report["status"] != "passed":
        raise SystemExit(report["error"])
    print("Original sysctl kselftest: 12 case IDs, 63 repetitions, no skips")


if __name__ == "__main__":
    main()
