#!/usr/bin/env python3
"""Verifica a limpeza com alvos descartáveis e publicações sintéticas."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class ArtifactTests(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="artifact fixture ")))
        self.scripts = self.root / "scripts"
        self.scripts.mkdir()
        for name in ("artifacts.py", "clean.sh", "doctor.sh"):
            shutil.copy2(Path(__file__).with_name(name), self.scripts)
        subprocess.run(["git", "init", "-q", self.root], check=True)

    def clean(self, *args):
        result = subprocess.run([self.scripts / "clean.sh", *args], text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def coverage(self, ident, *, complete=True, keep=False):
        run = self.root / "target" / "coverage-runs" / ident
        build = run / "workspace" / "debug"
        build.mkdir(parents=True)
        (build / "installapps").write_text("compilação sintética")
        (run / "lock").touch()
        publication = self.root / "coverage" / "runs" / f"{ident}.published"
        if complete:
            publication.mkdir(parents=True)
            reports = {}
            for name in ("workspace.lcov", "box-desktop.lcov", "summary.txt", "report.txt"):
                payload = b"synthetic producer-validated report"
                (publication / name).write_bytes(payload)
                reports[name] = hashlib.sha256(payload).hexdigest()
            (run / "completed.json").write_text(json.dumps({
                "version": 1, "kind": "coverage", "keep": keep,
                "publication": publication.name, "reports": reports,
            }))
        return run, publication

    def test_default_status_dry_run_and_repeated_cleanup(self):
        run, publication = self.coverage("run.finished")
        manifest = run / "completed.json"
        before = manifest.read_bytes()
        self.assertIn("Potencialmente recuperável", self.clean())
        self.assertIn("elegível", self.clean("--coverage", "--dry-run"))
        self.assertIn("Preservados", self.clean("--tests"))
        self.assertTrue((run / "workspace").exists())
        self.assertIn("removido", self.clean("--coverage"))
        self.assertIn("somente evidências", self.clean("--coverage"))
        self.assertEqual(manifest.read_bytes(), before)
        self.assertTrue((publication / "workspace.lcov").is_file())

    def test_cleanup_recovers_after_only_workspace_was_released(self):
        run, publication = self.coverage("run.partialcleanup")
        workspace = run / "workspace"
        box = run / "box.synthetic"
        (box / "target" / "debug").mkdir(parents=True)
        (box / "box-desktop.lcov").write_text("evidência da jornada")
        shutil.rmtree(workspace)
        self.assertIn("box.synthetic/target", self.clean("--coverage", "--dry-run"))
        self.assertIn("removido", self.clean("--coverage"))
        self.assertFalse((box / "target").exists())
        self.assertTrue((box / "box-desktop.lcov").exists())
        self.assertTrue(publication.is_dir())

    def test_interrupted_explicit_unknown_and_incomplete_stay(self):
        interrupted, _ = self.coverage("run.interrupted", complete=False)
        kept, _ = self.coverage("run.kept", keep=True)
        incomplete, publication = self.coverage("run.incomplete")
        (publication / "summary.txt").unlink()
        moved, published = self.coverage("run.altered")
        (published / "summary.txt").write_text("altered")
        unknown, _ = self.coverage("run.unknown")
        (unknown / "workspace" / "unrecognized").touch()
        output = self.clean("--coverage")
        for run in (interrupted, kept, incomplete, moved, unknown):
            self.assertIn(run.name, output)
            self.assertTrue((run / "workspace").is_dir())

    def test_active_and_two_concurrent_cleaners(self):
        run, _ = self.coverage("run.active")
        with (run / "lock").open("rb") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assertIn("trava ocupada", self.clean("--coverage"))
            self.assertTrue((run / "workspace").is_dir())
        argv = [self.scripts / "clean.sh", "--coverage"]
        with subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as first:
            second = self.clean("--coverage")
            one, err = first.communicate(timeout=10)
            self.assertEqual(first.returncode, 0, err)
        self.assertEqual(sum("removido" in output for output in (one, second)), 1)

    def test_links_and_tracked_files(self):
        protected = self.root / "outside"
        protected.mkdir()
        (protected / "keep").touch()
        linked, _ = self.coverage("run.linked")
        shutil.rmtree(linked / "workspace")
        (linked / "workspace").symlink_to(protected, target_is_directory=True)
        nested, _ = self.coverage("run.nested")
        (nested / "workspace" / "debug" / "link").symlink_to(protected, target_is_directory=True)
        tracked, _ = self.coverage("run.tracked")
        subprocess.run(["git", "add", tracked / "workspace" / "debug" / "installapps"],
                       cwd=self.root, check=True)
        self.assertIn("arquivos versionados", self.clean("--coverage"))
        self.assertTrue((protected / "keep").is_file())
        self.assertTrue((linked / "workspace").is_symlink())
        self.assertTrue((tracked / "workspace").is_dir())
        self.assertFalse((nested / "workspace").exists())

    def test_storage_doctor_and_category_isolation(self):
        run, _ = self.coverage("run.finished")
        with os.fdopen(os.open(run / "lock", os.O_RDONLY), "rb") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            snapshot = subprocess.check_output([self.scripts / "doctor.sh", "--storage", "--json"])
            data = json.loads(snapshot)
            self.assertEqual(data["storage"]["recoverable_bytes"], 0)
            self.assertEqual(data["artifacts"][0]["reason"], "trava ocupada")
        for kind, parent, prefix in (("tests", "test-runs", "box"), ("packaging", "packaging-runs", "appimage")):
            location = self.root / "target" / parent / f"{prefix}.finished"
            (location / "build" / "release").mkdir(parents=True)
            (location / "lock").touch()
            (location / "completed.json").write_text(json.dumps({"version": 1, "kind": kind, "keep": False}))
            self.assertIn("elegível", self.clean(f"--{kind}", "--dry-run"))
            self.assertIn("removido", self.clean(f"--{kind}"))
            self.assertFalse((location / "build").exists())
        self.assertTrue((run / "workspace").is_dir())


if __name__ == "__main__":
    unittest.main()
