#!/usr/bin/env python3
"""Regression checks for coverage evidence and LCOV consolidation."""
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    "coverage_summary", Path(__file__).with_name("coverage-summary.py")
)
summary = importlib.util.module_from_spec(spec)
spec.loader.exec_module(summary)


class CoverageTests(unittest.TestCase):
    def test_rejects_record_missing_terminator_before_next_source(self):
        with self.assertRaisesRegex(ValueError, "incompleto"):
            summary.line_counts(iter([
                "SF:core/src/first.rs\n", "LF:1\n", "LH:1\n",
                "SF:core/src/second.rs\n", "DA:1,1\n", "LF:1\n", "LH:1\n",
                "end_of_record\n",
            ]))

    def test_rejects_incompatible_desktop_lines(self):
        filename = Path("desktop/src/editor.rs")
        with self.assertRaisesRegex(ValueError, "não correspondem"):
            summary.include_box_journey(
                {filename: summary.Coverage(1, 0, {1: False})},
                {filename: summary.Coverage(1, 1, {2: True})},
            )

class CoverageExecutionTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="coverage test ")))
        self.bin = self.root / "mock bin"
        self.bin.mkdir()
        self.scripts = self.root / "scripts"
        self.scripts.mkdir()
        self.env = {
            "PATH": f"{self.bin}:{os.environ['PATH']}",
            "HOME": str(self.root),
            "LLVM_PROFDATA": str(self.bin / "llvm-profdata"),
            "LLVM_COV": str(self.bin / "llvm-cov"),
        }
        subprocess.run(["git", "init", "--quiet", self.root], check=True, env=self.env)
        for name in ("Cargo.toml", "Cargo.lock"):
            (self.root / name).touch()
        for name in ("core", "infra", "desktop", "data"):
            (self.root / name).mkdir()
        for name in ("artifacts.py", "clean.sh", "coverage.sh", "coverage-summary.py", "coverage-limits.tsv"):
            shutil.copy2(Path(__file__).with_name(name), self.scripts)
        for name in ("accessibility.py", "discovery-fixture.rs"):
            (self.scripts / name).touch()

        self.executable(self.scripts / "test-e2e.sh", """
            if [[ -v OMIT_GTK_PROFILE ]]; then exit 0; fi
            printf 'profile' > "${LLVM_PROFILE_FILE//%p-%m/fixture}"
            if [[ -v INTERRUPT_GTK ]]; then kill -TERM "$$"; fi
        """)
        self.executable(self.scripts / "test-boxes.sh", """
            mkdir -p "$INSTALLAPPS_BOX_COVERAGE_DIR/target/debug"
            printf 'profile' > "$INSTALLAPPS_BOX_COVERAGE_DIR/box.profraw"
            cat desktop.lcov > "$2"
        """)
        self.executable(self.bin / "rustc", "printf 'mock rustc\n'")
        self.executable(self.bin / "pkg-config", "printf '4.8.0\n'")
        self.executable(self.bin / "llvm-cov", "exit 0")
        self.executable(self.bin / "llvm-profdata", """
            if [[ -v BROKEN_PROFILE ]]; then exit 1; fi
        """)
        self.executable(self.bin / "cargo", """
            case "$*" in
              'llvm-cov show-env --sh')
                printf 'export CARGO_LLVM_COV_TARGET_DIR=%q\n' "$CARGO_TARGET_DIR" ;;
              'test --workspace --locked')
                printf '.\n' >> test-runs
                if [[ ! -v OMIT_PROFILE ]]; then
                  printf 'profile' > "${LLVM_PROFILE_FILE//%p-%m/fixture}"
                fi ;;
              'build --locked -p installapps')
                mkdir -p "$CARGO_TARGET_DIR/debug"
                cp -p mock-app "$CARGO_TARGET_DIR/debug/installapps" ;;
              'llvm-cov report --failure-mode any --lcov --output-path '*)
                cat core.lcov infra.lcov desktop.lcov  > "$7" ;;
              *) printf 'mock cargo\n' ;;
            esac
        """)
        self.executable(self.root / "mock-app", """
            printf 'profile' > "${LLVM_PROFILE_FILE//%p-%m/fixture}"
            case "$*" in
              --version) echo 'InstallApps 1' ;;
              --build-info) echo format=cargo ;;
              --diagnose) echo 'executable="mock"' ;;
              '--diagnose --sanitized') echo 'executable=[omitido]' ;;
              --check-runtime) ;;
              '--check-runtime '*) echo 'O GIO não conseguiu carregar o lançador.'; exit 1 ;;
              '') echo 'A sessão de manutenção do InstallApps está bloqueada.'; exit 1 ;;
            esac
        """)
        (self.root / ".gitignore").write_text("*.profraw\n")
        for layer in ("core", "infra", "desktop"):
            (self.root / f"{layer}.lcov").write_text(
                f"SF:{layer}/src/lib.rs\nDA:1,1\nLF:1\nLH:1\nend_of_record\n"
            )

    def executable(self, path, body):
        path.write_text("#!/bin/bash\nset -eu\n" + body)
        path.chmod(0o700)

    def run_coverage(self, *args, status=0):
        result = subprocess.run(
            [self.scripts / "coverage.sh", "--strict", *args],
            cwd=self.root, env=self.env, capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, status, result.stdout + result.stderr)
        return result

    def run_dir(self):
        return next((self.root / "target" / "coverage-runs").glob("run.*"))

    def test_rejects_missing_profile(self):
        self.env["OMIT_PROFILE"] = "1"
        result = self.run_coverage(status=1)
        self.assertIn("Perfis LLVM ausentes na etapa rust", result.stderr)
        self.assertFalse((self.root / "coverage").exists())

    def test_rejects_profile_when_llvm_fails(self):
        self.env["BROKEN_PROFILE"] = "1"
        result = self.run_coverage(status=1)
        self.assertIn("Perfis LLVM incompatíveis", result.stderr)

    def test_resume_retries_interrupted_phase_only(self):
        self.env["OMIT_GTK_PROFILE"] = "1"
        result = self.run_coverage(status=1)
        self.assertIn("Perfis LLVM ausentes na etapa principal", result.stderr)
        run = self.run_dir()
        del self.env["OMIT_GTK_PROFILE"]
        result = self.run_coverage("--resume", run.name)
        self.assertIn("Reutilizando etapa rust", result.stdout)
        self.assertIn("Reutilizando etapa runtime", result.stdout)
        self.assertFalse((run / "workspace").exists())
        self.assertEqual(sum(path.is_dir() for path in run.glob("principal.*")), 2)
        self.assertEqual((self.root / "test-runs").read_text(), ".\n")

    def test_resume_after_signal_ignores_unsealed_profile(self):
        self.env["INTERRUPT_GTK"] = "1"
        self.run_coverage(status=143)
        run = self.run_dir()
        stale, = run.glob("principal.*/*.profraw")
        self.assertFalse((run / "principal.sha256.attempt").exists())
        del self.env["INTERRUPT_GTK"]
        resumed = self.run_coverage("--resume", run.name)
        self.assertIn("Reutilizando etapa runtime", resumed.stdout)
        self.assertNotIn(str(stale.parent), (run / "principal.sha256.attempt").read_text())
        self.assertTrue(stale.is_file())
        self.assertFalse((run / "workspace").exists())

    def test_success_releases_targets_and_preserves_publication(self):
        self.run_coverage()
        run = self.run_dir()
        self.assertFalse((run / "workspace").exists())
        self.assertFalse(next(run.glob("box.*/box-desktop.lcov")).parent.joinpath("target").exists())
        publication, = (self.root / "coverage" / "runs").iterdir()
        self.assertEqual(sorted(path.name for path in publication.iterdir()),
                         ["box-desktop.lcov", "report.txt", "summary.txt", "workspace.lcov"])
        self.assertIn("já foram liberados", self.run_coverage("--resume", run.name, status=1).stderr)

    def test_incomplete_consolidation_remains_recoverable(self):
        (self.root / "infra.lcov").write_text("")
        result = self.run_coverage(status=1)
        self.assertIn("Relatórios LCOV incompletos", result.stderr)
        self.assertTrue((self.run_dir() / "workspace").is_dir())
        self.assertFalse((self.root / "coverage").exists())

    def test_gate_failure_preserves_targets_and_publishes_report(self):
        (self.root / "infra.lcov").write_text(
            "SF:infra/src/lib.rs\nDA:1,1\nDA:2,0\nLF:2\nLH:1\nend_of_record\n"
        )
        result = self.run_coverage(status=1)
        self.assertIn("Relatórios consolidados", result.stdout)
        self.assertTrue((self.run_dir() / "workspace").is_dir())
        self.assertFalse((self.run_dir() / "completed.json").exists())

    def test_resume_reuses_complete_evidence_and_rejects_changed_executable(self):
        self.run_coverage("--keep-artifacts")
        run = self.run_dir()
        (self.root / "core" / "unrelated.profraw").write_text("conventional build")
        result = self.run_coverage("--resume", run.name)
        self.assertIn("Reutilizando etapa box", result.stdout)
        self.assertEqual((self.root / "test-runs").read_text(), ".\n")
        (run / "workspace" / "debug" / "installapps").write_text("modified")
        result = self.run_coverage("--resume", run.name, status=1)
        self.assertIn("Objetos instrumentados ausentes ou alterados", result.stderr)


if __name__ == "__main__":
    unittest.main()
