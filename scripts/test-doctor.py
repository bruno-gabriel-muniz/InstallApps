#!/usr/bin/env python3
"""Exercise the doctor CLI using a controlled PATH, without package changes."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

DOCTOR = Path(__file__).with_name("doctor.sh").resolve()


class DoctorTests(unittest.TestCase):
    def setUp(self):
        root = self.enterContext(tempfile.TemporaryDirectory(prefix="doctor test "))
        self.root = Path(root)
        self.bin = self.root / "mock bin"
        self.bin.mkdir()
        self.env = {
            "PATH": str(self.bin),
            "HOME": root,
            "TMPDIR": root,
            "CARGO_TARGET_DIR": str(self.root / "new target"),
        }
        for tool in ("bash", "df", "uname"):
            (self.bin / tool).symlink_to(f"/usr/bin/{tool}")
        self.mock("rustc", "printf 'rustc 1.89.1 (mock)\\n'")
        self.mock("cargo", "printf 'cargo 1.89.1 (mock)\\n'")
        self.mock("cc", "exit 0")
        self.mock("pkg-config", """case "$1" in --modversion) printf '4.8.0\\n';; esac""")

    def mock(self, name, body):
        program = self.bin / name
        program.unlink(missing_ok=True)
        program.write_text(f"#!/bin/bash\n{body}\n")
        program.chmod(0o700)

    def run_doctor(self, *args, status=0):
        result = subprocess.run([DOCTOR, *args], env=self.env, capture_output=True, text=True)
        self.assertEqual(result.returncode, status, result.stdout + result.stderr)
        if "--json" not in args or status == 2:
            return result
        data = json.loads(result.stdout)
        self.assertEqual(data["schema_version"], 1)
        checks = {check["id"]: check for check in data["checks"]}
        self.assertEqual(len(checks), len(data["checks"]))
        return checks

    def test_build_with_spaces(self):
        checks = self.run_doctor("--json", "--build")
        self.assertEqual(checks["gtk4"]["status"], "OK")
        self.assertEqual(checks["cargo-target"]["status"], "OK")
        self.assertEqual(checks["clippy"]["status"], "WARN")
        self.assertFalse(Path(self.env["CARGO_TARGET_DIR"]).exists())

    def test_missing_required(self):
        (self.bin / "pkg-config").unlink()
        checks = self.run_doctor("--build", "--json", status=1)
        self.assertEqual(checks["pkg-config"]["reason"], "missing")
        self.assertEqual(checks["gtk4"]["status"], "SKIP")

    def test_old_gtk(self):
        self.mock("pkg-config", """case "$1" in --modversion) printf '4.6.0\\n';; esac""")
        self.assertEqual(self.run_doctor("--build", "--json", status=1)["gtk4"]["reason"], "incompatible")

    def test_incompatible_rust(self):
        for version in ("1.88.0", "1.100.0-nightly"):
            with self.subTest(version=version):
                self.mock("rustc", f"printf 'rustc {version} (mock)\\n'")
                checks = self.run_doctor("--build", "--json", status=1)
                self.assertEqual(checks["rustc"]["reason"], "incompatible")

    def test_optional_missing(self):
        checks = self.run_doctor("--json")
        self.assertEqual(checks["podman"]["status"], "WARN")
        self.assertEqual(checks["podman"]["scope"], "host")
        self.assertEqual(checks["ollama-service"]["status"], "SKIP")

    def test_incomplete_environment(self):
        del self.env["HOME"]
        self.env["TMPDIR"] = str(self.root / "missing")
        checks = self.run_doctor("--json", status=1)
        self.assertEqual(checks["home"]["status"], "ERROR")
        self.assertEqual(checks["temp"]["reason"], "unavailable")

    def test_gui_checks_the_callers_locale(self):
        self.mock("locale", """if [[ $LC_ALL == C.UTF-8 ]]; then echo UTF-8; else echo ASCII; fi""")
        self.env["INSTALLAPPS_BIN"] = "/usr/bin/bash"
        self.env["LC_CTYPE"] = "C"
        checks = self.run_doctor("--gui", "--json", status=1)
        self.assertEqual(checks["gui-locale"]["reason"], "incompatible")
        self.env["LC_CTYPE"] = "C.UTF-8"
        checks = self.run_doctor("--gui", "--json", status=1)
        self.assertEqual(checks["gui-locale"]["status"], "OK")

    def test_external_failure_keeps_output_private(self):
        self.mock("rustc", "printf 'secret-test-value\\n' >&2; exit 1")
        checks = self.run_doctor("--build", "--json", status=1)
        self.assertEqual(checks["rustc"]["reason"], "unavailable")
        self.assertNotIn("secret-test-value", json.dumps(checks))

    def test_invalid_and_internal_failure(self):
        self.run_doctor("--json", "--build", "--gui", status=2)
        self.run_doctor("--unknown", status=2)
        self.assertIn("Uso:", self.run_doctor("--help").stdout)
        self.mock("uname", "exit 1")
        result = self.run_doctor("--json", status=2)
        self.assertIn("Falha interna", result.stderr)
        self.assertEqual(result.stdout, "")


if __name__ == "__main__":
    unittest.main()
