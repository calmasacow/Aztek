"""Tests tools/build-jobs.sh, and tools/build-jobs.ps1 where there is a PowerShell, on machines made up here."""
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SETTINGS = ("AZTEK_JOBS", "CARGO_BUILD_JOBS", "CMAKE_BUILD_PARALLEL_LEVEL")
PAGE = 16384
VM_STAT = """Mach Virtual Memory Statistics: (page size of %d bytes)
Pages free:                               %d.
Pages active:                             400000.
Pages inactive:                           390000.
Pages speculative:                        1000.
Pages wired down:                         150000.
Pages purgeable:                          %d.
"Translation faults":                     123456789.
File-backed pages:                        %d.
Anonymous pages:                          500000.
Pages occupied by compressor:             90000.
"""


def environment(**settings):
    env = {k: v for k, v in os.environ.items() if k not in SETTINGS}
    env.update(settings)
    return env


@unittest.skipIf(os.name == "nt", "the shell script's made-up machines need a Unix")
class Shell(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.dir = pathlib.Path(folder.name)

    def program(self, name, text):
        path = self.dir / name
        path.write_text("#!/bin/sh\ncat <<'EOF'\n%s\nEOF\n" % text)
        path.chmod(0o755)

    def jobs(self, **settings):
        env = environment(AZTEK_MEMINFO=str(self.dir / "meminfo"), AZTEK_CGROUP=str(self.dir / "cgroup"), **settings)
        env["PATH"] = "%s:%s" % (self.dir, env["PATH"])
        run = subprocess.run([str(ROOT / "tools/build-jobs.sh")], env=env, capture_output=True, text=True)
        return int(run.stdout) if run.returncode == 0 else None

    def linux(self, cores, free_mb):
        self.program("uname", "Linux")
        self.program("nproc", str(cores))
        (self.dir / "meminfo").write_text("MemTotal: 99999999 kB\nMemFree: 1024 kB\nMemAvailable: %d kB\n" % (free_mb * 1024))

    def mac(self, cores, free_mb):
        self.program("uname", "Darwin")
        self.program("sysctl", str(cores))
        pages = free_mb * 1048576 // PAGE // 4
        self.program("vm_stat", VM_STAT % (PAGE, pages, pages, pages * 2))

    def test_cores_limit_a_machine_with_memory(self):
        for cores, jobs in ((1, 1), (4, 3), (8, 6), (32, 30)):
            self.linux(cores, 200000)
            self.assertEqual(self.jobs(), jobs)
            self.mac(cores, 200000)
            self.assertEqual(self.jobs(), jobs)

    def test_memory_limits_a_machine_with_cores(self):
        for free, jobs in ((500, 1), (4096, 1), (8192, 3), (16384, 7)):
            self.linux(16, free)
            self.assertEqual(self.jobs(), jobs)
            self.mac(16, free)
            self.assertEqual(self.jobs(), jobs)

    def test_a_container_s_limit_counts(self):
        self.linux(16, 64000)
        (self.dir / "cgroup").mkdir()
        (self.dir / "cgroup/memory.max").write_text("%d\n" % (10240 * 1048576))
        (self.dir / "cgroup/memory.current").write_text("%d\n" % (2048 * 1048576))
        self.assertEqual(self.jobs(), 3)
        (self.dir / "cgroup/memory.max").write_text("max\n")
        self.assertEqual(self.jobs(), 14)

    def test_cargo_s_and_cmake_s_settings_only_lower_it(self):
        self.linux(16, 64000)
        self.assertEqual(self.jobs(CARGO_BUILD_JOBS="2"), 2)
        self.assertEqual(self.jobs(CMAKE_BUILD_PARALLEL_LEVEL="1"), 1)
        self.assertEqual(self.jobs(CARGO_BUILD_JOBS="99"), 14)
        self.linux(16, 2000)
        self.assertEqual(self.jobs(CARGO_BUILD_JOBS="8"), 1)

    def test_aztek_jobs_wins(self):
        self.linux(4, 2000)
        self.assertEqual(self.jobs(AZTEK_JOBS="12", CARGO_BUILD_JOBS="2"), 12)
        self.assertIsNone(self.jobs(AZTEK_JOBS="0"))
        self.assertIsNone(self.jobs(AZTEK_JOBS="many"))

    def test_nothing_readable_builds_one_at_a_time(self):
        self.program("uname", "Linux")
        self.program("nproc", "")
        self.assertEqual(self.jobs(), 1)


POWERSHELL = shutil.which("pwsh") or shutil.which("powershell")


@unittest.skipUnless(POWERSHELL, "no PowerShell here")
class PowerShell(unittest.TestCase):
    def jobs(self, cores, free_mb, **settings):
        run = subprocess.run(
            [POWERSHELL, "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(ROOT / "tools/build-jobs.ps1"),
             "-Cores", str(cores), "-FreeMB", str(free_mb)],
            env=environment(**settings), capture_output=True, text=True)
        return int(run.stdout.split()[-1]) if run.returncode == 0 else None

    def test_the_same_numbers_as_the_shell(self):
        for cores, free, jobs in ((1, 200000, 1), (4, 200000, 3), (8, 200000, 6), (32, 200000, 30), (16, 500, 1),
                                  (16, 8192, 3), (16, 16384, 7)):
            self.assertEqual(self.jobs(cores, free), jobs)

    def test_settings(self):
        self.assertEqual(self.jobs(16, 64000, CARGO_BUILD_JOBS="2"), 2)
        self.assertEqual(self.jobs(16, 64000, CARGO_BUILD_JOBS="99"), 14)
        self.assertEqual(self.jobs(4, 2000, AZTEK_JOBS="12", CARGO_BUILD_JOBS="2"), 12)
        self.assertIsNone(self.jobs(4, 2000, AZTEK_JOBS="many"))


if __name__ == "__main__":
    unittest.main()
