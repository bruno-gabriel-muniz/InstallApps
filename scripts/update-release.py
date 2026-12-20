#!/usr/bin/env python3
"""Review a signed release and explicitly apply its already downloaded package."""
import argparse
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
from package import semver

REPO = "https://github.com/bruno-gabriel-muniz/InstallApps"
ROOT = Path(__file__).resolve().parent.parent
ASSETS = {
    "native": "installapps-linux-x86_64.tar.gz",
    "appimage": "InstallApps-x86_64.AppImage",
}


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def validate(manifest):
    if not isinstance(manifest, dict) or set(manifest) != {"schema", "repository", "version", "commit", "assets"}:
        raise ValueError("Estrutura de manifesto desconhecida.")
    if manifest["schema"] != 1 or manifest["repository"] != REPO:
        raise ValueError("Origem ou esquema de manifesto desconhecido.")
    version = manifest["version"]
    parsed = semver(version)
    if not re.fullmatch(r"[a-f0-9]{40}", manifest["commit"]):
        raise ValueError("Commit de origem inválido.")
    assets = manifest["assets"]
    if not isinstance(assets, dict) or set(assets) != set(ASSETS):
        raise ValueError("Formatos de distribuição inválidos.")
    for fmt, asset in assets.items():
        if not isinstance(asset, dict) or set(asset) != {"name", "architecture", "sha256"}:
            raise ValueError("Estrutura do pacote inválida.")
        if asset["name"] != ASSETS[fmt] or asset["architecture"] != "x86_64":
            raise ValueError("Nome ou arquitetura inválida.")
        if not re.fullmatch(r"[a-f0-9]{64}", asset["sha256"]):
            raise ValueError("SHA-256 de pacote inválido.")
    return parsed


def metadata(target):
    native = dict(
        line.split("=", 1)
        for line in (target / "native-build-info.txt").read_text().splitlines()
    )
    appimage = dict(
        line.split("=", 1)
        for line in (target / "appimage-build-info.txt").read_text().splitlines()
    )
    for key in ("version", "commit", "source_sha256", "architecture"):
        if native[key] != appimage[key]:
            raise ValueError("Os dois pacotes precisam usar o mesmo código e arquitetura.")
    if native["architecture"] != "x86_64" or native["source_state"] != "clean" or appimage["source_state"] != "clean":
        raise ValueError("Gere o manifesto de release em uma árvore limpa x86_64.")
    manifest = {
        "schema": 1,
        "repository": REPO,
        "version": native["version"],
        "commit": native["commit"],
        "assets": {
            fmt: {"name": name, "architecture": "x86_64", "sha256": digest(target / name)}
            for fmt, name in ASSETS.items()
        },
    }
    validate(manifest)
    return manifest


def signed_manifest(manifest, signature, keyring):
    # Capture a bounded, private copy. Parse the same bytes checked by gpgv.
    with manifest.open("rb") as source:
        body = source.read(65537)
    with signature.open("rb") as source:
        signed = source.read(65537)
    if not 0 < len(body) <= 65536 or not 0 < len(signed) <= 65536:
        raise ValueError("Tamanho de manifesto ou assinatura inválido.")
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        (work / "manifest").write_bytes(body)
        (work / "signature").write_bytes(signed)
        status = subprocess.run(
            ["gpgv", "--homedir", directory, "--keyring", str(keyring.resolve(strict=True)),
             str(work / "signature"), str(work / "manifest")],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            timeout=15, check=False,
        )
        if status.returncode:
            raise ValueError("Assinatura de release inválida para a chave confiada.")
    return json.loads(body), hashlib.sha256(body).hexdigest()


def installed():
    installer = ROOT / "install.sh"
    verified = subprocess.check_output([installer, "--check"], text=True).splitlines()
    banner = next((line for line in verified if line.startswith("InstallApps ")), "").split()
    if len(banner) < 2:
        raise ValueError("Versão instalada não identificada.")
    prefix = Path(os.environ.get("PREFIX") or Path.home() / ".local")
    with (prefix / "bin/installapps").open("rb") as binary:
        binary.seek(8)
        fmt = "appimage" if binary.read(3) == b"AI\x02" else "native"
    return banner[1], fmt


def update(args):
    manifest, manifest_hash = signed_manifest(args.manifest, args.signature, args.keyring)
    candidate = validate(manifest)
    current, fmt = installed()
    if platform.machine() != "x86_64":
        raise ValueError("Manifesto incompatível com a arquitetura atual.")
    if not candidate[3] and not args.allow_prerelease:
        raise ValueError("Use --allow-prerelease para escolher explicitamente esta prévia.")
    if candidate <= semver(current):
        raise ValueError("O manifesto não oferece uma versão mais recente.")
    version = manifest["version"]
    asset = manifest["assets"][fmt]
    approval = hashlib.sha256(f"{manifest_hash} {current} {fmt}".encode()).hexdigest()
    print(f"Instalada {current} · candidata {version} · {fmt}\n"
          f"Origem {REPO}\nCommit {manifest['commit']}\n"
          f"Alterações {REPO}/releases/tag/v{version}\n"
          f"Pacote {asset['name']}\nSHA-256 {asset['sha256']}\n"
          f"Aprovação {approval}", flush=True)
    if args.command == "apply":
        if args.approve != approval:
            raise ValueError("O manifesto ou a instalação difere da aprovação. Repita a revisão.")
        if args.package.name != asset["name"]:
            raise ValueError("Escolha o pacote do formato instalado.")
        # The installer rechecks the hash of its private copy before executing
        # it and independently checks the running instance before publication.
        subprocess.run(
            [
                ROOT / "install.sh", "--update", args.package, "--sha256", asset["sha256"],
                "--expected-current", current, "--expected-version", version,
            ],
            check=True,
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    generate = commands.add_parser("metadata")
    generate.add_argument("directory", type=Path)
    for action in ("review", "apply"):
        command = commands.add_parser(action)
        for name in ("manifest", "signature", "keyring"):
            command.add_argument(name, type=Path)
        command.add_argument("--allow-prerelease", action="store_true")
        if action == "apply":
            command.add_argument("package", type=Path)
            command.add_argument("--approve", required=True)
    args = parser.parse_args()
    try:
        if args.command == "metadata":
            print(json.dumps(metadata(args.directory), indent=2, sort_keys=True))
        else:
            update(args)
    except (OSError, TypeError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"Falha na manutenção: {error}")


if __name__ == "__main__":
    main()
