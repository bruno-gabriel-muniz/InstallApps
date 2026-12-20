#!/usr/bin/env python3
import contextlib
import importlib.util
import io
import json
import platform
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), ROOT / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


flatpak = load("diagnose-flatpak")
update = load("update-release")
package = load("package")


class FlatpakDiagnosis(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.cli = self.root / "flatpak"

    def report(self, user, system):
        self.cli.write_text(
            '#!/bin/sh\ncase "$2" in\n'
            f'--user) printf "%s" "{user}";;\n'
            f'--system) printf "%s" "{system}";;\nesac\n'
        )
        self.cli.chmod(0o700)
        with contextlib.redirect_stdout(io.StringIO()) as output:
            flatpak.scopes(self.cli, self.root)
        return output.getvalue().splitlines()

    def test_identifies_no_user_remote_and_system_only_flathub(self):
        self.assertIn("flatpak_scope=no-enabled-user-remote", self.report("", ""))
        output = self.report("local-disabled\tdisabled\n", "flathub\tsystem\n")
        self.assertIn("flatpak_user_disabled=1", output)
        self.assertIn("flatpak_scope=system-only", output)
        self.assertIn("flathub_scope=system-only", output)
        self.assertNotIn("local-disabled", "\n".join(output))

    def test_diagnostics_are_local_and_do_not_reveal_remote_configuration(self):
        repo = self.root / "repo"
        repo.mkdir()
        (repo / "config").write_text(
            '[remote "private-origin"]\nurl=https://example.invalid/SENSITIVE\ngpg-verify=true\n'
            '[remote "untrusted"]\nurl=https://other.invalid/\ngpg-verify=false\n'
        )
        (repo / "private-origin.trustedkeys.gpg").write_bytes(b"not a real key")
        stream = self.root / "appstream/private-origin" / platform.machine() / "active"
        stream.mkdir(parents=True)
        (stream / "appstream.xml").write_text("<components/>")
        output = self.report("private-origin\tuser\nuntrusted\tuser\n", "")
        self.assertIn("flatpak_missing_gpg_configuration=1", output)
        self.assertIn("flatpak_appstream_fresh=1", output)
        self.assertNotIn("SENSITIVE", "\n".join(output))
        self.assertNotIn("private-origin", "\n".join(output))

    def test_missing_invalid_and_readable_cache(self):
        index = self.root / "flatpak-v1.json"
        self.assertEqual(flatpak.cache(index), "missing")
        index.write_bytes(b"{bad json")
        self.assertEqual(flatpak.cache(index), "invalid")
        index.write_text(json.dumps({"version": 1, "arch": platform.machine(), "sources": []}))
        self.assertEqual(flatpak.cache(index), "readable")


class UpdateManifest(unittest.TestCase):
    def manifest(self):
        return {
            "schema": 1, "repository": update.REPO, "version": "0.2.0", "commit": "a" * 40,
            "assets": {
                fmt: {"name": name, "architecture": "x86_64", "sha256": "b" * 64}
                for fmt, name in update.ASSETS.items()
            },
        }

    def test_manifest_restricts_origin_asset_architecture_and_hash(self):
        self.assertEqual(update.validate(self.manifest())[:3], (0, 2, 0))
        for field, value in (("name", "../other.sh"), ("architecture", "aarch64"), ("sha256", "wrong")):
            manifest = self.manifest()
            manifest["assets"]["native"][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                update.validate(manifest)
        manifest = self.manifest()
        manifest["repository"] = "https://example.invalid"
        with self.assertRaises(ValueError):
            update.validate(manifest)

    def test_semver_downgrades_and_prereleases_use_numeric_precedence(self):
        self.assertLess(package.semver("0.1.0-alpha.2"), package.semver("0.1.0-alpha.10"))
        self.assertLess(package.semver("0.1.0-rc.1"), package.semver("0.1.0"))
        self.assertEqual(package.semver("0.1.0+local"), package.semver("0.1.0+remote"))
        with self.assertRaises(ValueError):
            package.semver("00.1.0")

    @unittest.skipUnless(shutil.which("gpg") and shutil.which("gpgv"), "GnuPG ausente")
    def test_review_authenticates_manifest_bytes_against_the_trusted_key(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            keyhome = root / "gnupg"
            keyhome.mkdir(mode=0o700)
            manifest = root / "release.json"
            signature = root / "release.json.sig"
            keyring = root / "trusted.gpg"
            release = self.manifest()
            manifest.write_text(json.dumps(release))
            gpg = ["gpg", "--homedir", str(keyhome), "--batch", "--quiet",
                   "--pinentry-mode", "loopback", "--passphrase", ""]
            subprocess.run(gpg + ["--quick-generate-key", "Release Fixture",
                                  "ed25519", "sign", "1d"], check=True, capture_output=True)
            subprocess.run(gpg + ["--output", str(keyring), "--export"],
                           check=True, capture_output=True)
            subprocess.run(gpg + ["--output", str(signature), "--detach-sign", str(manifest)],
                           check=True, capture_output=True)
            verified, _ = update.signed_manifest(manifest, signature, keyring)
            self.assertEqual(verified, release)
            release["version"] = "1.0.0"
            manifest.write_text(json.dumps(release))
            with self.assertRaisesRegex(ValueError, "Assinatura de release inválida"):
                update.signed_manifest(manifest, signature, keyring)

    @unittest.skipUnless(shutil.which("gpgv"), "gpgv ausente")
    def test_rejects_missing_signature_trust_before_accessing_installation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root / "release.json"
            manifest.write_text(json.dumps(self.manifest()))
            signature = root / "release.json.sig"
            signature.write_bytes(b"invalid test signature")
            keyring = root / "empty.gpg"
            keyring.touch()
            with patch.object(update, "installed") as installed:
                with self.assertRaisesRegex(ValueError, "Assinatura de release inválida"):
                    update.signed_manifest(manifest, signature, keyring)
                installed.assert_not_called()


if __name__ == "__main__":
    unittest.main(verbosity=2)
