#!/usr/bin/env python3
"""Ciclo de vida dos alvos especializados do InstallApps."""
import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target"
RUNS = {
    "coverage": ("coverage-runs", "run"),
    "tests": ("test-runs", "box"),
    "packaging": ("packaging-runs", "appimage"),
}
HISTORICAL = {
    "coverage": ("gui-v03-coverage-final", "gui-v03-coverage", "coverage-run",
                 "coverage-checkpoint", "coverage-flatpak-stage", "coverage-backend"),
    "tests": ("box-journey",),
    "packaging": ("appimage-build",),
}
REPORTS = ("workspace.lcov", "box-desktop.lcov", "summary.txt", "report.txt")
CARGO_FILES = {"CACHEDIR.TAG", ".rustc_info.json", ".cargo-lock", ".cargo-build-lock",
               ".cargo-artifact-lock", "debug", "release", "tmp", "InstallApps-profraw-list",
               "InstallApps.profdata"}
OWNER = os.getuid()


def run_path(kind, ident):
    parent, prefix = RUNS[kind]
    if not re.fullmatch(rf"{prefix}\.[a-zA-Z0-9_]+", ident):
        raise ValueError("identificador de execução inválido")
    return TARGET / parent / ident


def mounts():
    fields = (line.split()[4] for line in Path("/proc/self/mountinfo").read_bytes().splitlines())
    return {Path(os.fsdecode(re.sub(rb"\\([0-7]{3})", lambda match: bytes([int(match[1], 8)]), field)))
            for field in fields}


def safe_dir(path, mount_points):
    current = ROOT
    device = ROOT.stat().st_dev
    for part in path.relative_to(ROOT).parts:
        current /= part
        info = current.lstat()
        if (not stat.S_ISDIR(info.st_mode) or info.st_uid != OWNER
                or info.st_dev != device or current in mount_points):
            raise ValueError(f"diretório fora do escopo seguro: {current.relative_to(ROOT)}")


def regular(path):
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_uid != OWNER:
        raise ValueError(f"arquivo fora do escopo seguro: {path.relative_to(ROOT)}")
    return info


def new_run(kind):
    parent, prefix = RUNS[kind]
    mount_points = mounts()
    for path in (TARGET, TARGET / parent):
        path.mkdir(exist_ok=True)
        safe_dir(path, mount_points)
    run = Path(tempfile.mkdtemp(prefix=f"{prefix}.", dir=TARGET / parent))
    (run / "lock").touch(mode=0o600)
    print(run)


def open_lock(run):
    path = run / "lock"
    regular(path)
    return os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb")


def verify_lock(run, fd):
    path_info = regular(run / "lock")
    fd_info = os.fstat(fd)
    if (fd_info.st_dev, fd_info.st_ino) != (path_info.st_dev, path_info.st_ino):
        raise ValueError("trava não corresponde à execução")
    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)


def report_hashes(run, publication, mount_points):
    if not re.fullmatch(re.escape(run.name) + r"\.[A-Za-z0-9]+", publication):
        raise ValueError("identificador de publicação inválido")
    directory = ROOT / "coverage" / "runs" / publication
    safe_dir(directory, mount_points)
    hashes = {}
    for name in REPORTS:
        path = directory / name
        if not regular(path).st_size:
            raise ValueError("relatório publicado incompleto")
        with path.open("rb") as stream:
            hashes[name] = hashlib.file_digest(stream, "sha256").hexdigest()
    return hashes


def read_marker(run):
    path = run / "completed.json"
    if regular(path).st_size > 4096:
        raise ValueError("marcador de conclusão inválido")
    marker = json.loads(path.read_text())
    if not isinstance(marker, dict) or marker.get("version") != 1:
        raise ValueError("marcador de conclusão inválido")
    return marker


def builds(kind, run):
    if kind != "coverage":
        return [run / "build"]
    paths = [run / "workspace"]
    for attempt in sorted(run.glob("box.*")):
        if re.fullmatch(r"box\.[A-Za-z0-9]+", attempt.name):
            paths.append(attempt / "target")
    return paths


def measure(*paths, apparent=False):
    if not paths:
        return 0
    command = ["du", "-sxc", "-B1"]
    if apparent:
        command.append("--apparent-size")
    size = subprocess.check_output([*command, "--", *paths]).splitlines()[-1]
    return int(size.split(None, 1)[0])


def eligible(kind, run, mount_points):
    marker = read_marker(run)
    if marker.get("kind") != kind:
        raise ValueError("marcador de outro fluxo")
    if marker.get("keep") is True:
        return [], "preservação explícita"
    if marker.get("keep") is not False:
        raise ValueError("política de retenção inválida")
    if kind == "coverage":
        publication = marker.get("publication")
        if not isinstance(publication, str) or report_hashes(run, publication, mount_points) != marker.get("reports"):
            raise ValueError("publicação alterada ou incompleta")
    paths = [path for path in builds(kind, run) if os.path.lexists(path)]
    for path in paths:
        safe_dir(path, mount_points)
        if any(point.is_relative_to(path) for point in mount_points):
            raise ValueError("alvo contém ponto de montagem")
        unknown = [
            item.name for item in path.iterdir()
            if item.name not in CARGO_FILES and not (
                kind == "coverage" and path.name == "workspace"
                and re.fullmatch(r"(?:rust|runtime|principal|v03|v04)-[\w.-]+\.profraw", item.name)
            )
        ]
        if unknown:
            raise ValueError("alvo contém entrada desconhecida")
        device = path.stat().st_dev
        for directory, folders, files in os.walk(path, followlinks=False):
            for name in folders + files:
                info = (Path(directory) / name).lstat()
                if (info.st_uid != OWNER or info.st_dev != device or name == ".git"
                        or not (stat.S_ISREG(info.st_mode) or stat.S_ISDIR(info.st_mode)
                                or stat.S_ISLNK(info.st_mode))):
                    raise ValueError("alvo contém entrada fora do escopo seguro")
        tracked = subprocess.check_output(["git", "ls-files", "-z", "--", path], cwd=ROOT)
        if tracked:
            raise ValueError("alvo contém arquivos versionados")
    return paths, "conclusão registrada" if paths else "somente evidências e metadados"


def cleanup(paths):
    size = measure(*paths, apparent=True)
    for path in paths:
        # rmtree usa descritores de diretório no Linux e não segue links simbólicos.
        shutil.rmtree(path)
    return size


def complete(kind, ident, publication, keep):
    run = run_path(kind, ident)
    mount_points = mounts()
    safe_dir(run, mount_points)
    verify_lock(run, 9)
    marker = {"version": 1, "kind": kind, "keep": keep}
    if kind == "coverage":
        marker.update(publication=publication, reports=report_hashes(run, publication, mount_points))
    with tempfile.NamedTemporaryFile(mode="w", dir=run, prefix=".completed.", delete=False) as output:
        json.dump(marker, output)
    os.replace(output.name, run / "completed.json")
    paths, _ = eligible(kind, run, mount_points)
    if paths:
        print(f"Alvos descartáveis liberados: {cleanup(paths)} bytes lógicos.")


def scan(kinds, remove, mount_points):
    rows = []
    for kind in kinds:
        parent = TARGET / RUNS[kind][0]
        try:
            safe_dir(parent, mount_points)
        except FileNotFoundError:
            continue
        except ValueError as error:
            rows.append((parent, 0, "preservado", str(error)))
            continue
        for run in sorted(parent.iterdir()):
            try:
                run_path(kind, run.name)
                safe_dir(run, mount_points)
                with open_lock(run) as lock:
                    verify_lock(run, lock.fileno())
                    paths, reason = eligible(kind, run, mount_points)
                    if paths:
                        if remove:
                            rows.append((run, cleanup(paths), "removido", reason))
                        else:
                            rows.extend((path, measure(path), "elegível", reason) for path in paths)
                    else:
                        rows.append((run, measure(run), "preservado", reason))
            except BlockingIOError:
                rows.append((run, None, "preservado", "trava ocupada"))
            except FileNotFoundError:
                rows.append((run, measure(run) if os.path.lexists(run) else 0, "preservado",
                             "execução sem conclusão ou publicação completa"))
            except (ValueError, PermissionError) as error:
                rows.append((run, measure(run), "preservado", str(error)))
    return rows


def inventory():
    # Uma leitura por árvore para os totais. O diagnóstico de outros modos não usa du.
    disk = os.statvfs(ROOT)
    paths = {"debug": ("debug",), "release": ("release",)}
    for kind, (parent, _) in RUNS.items():
        paths[kind] = (parent, *HISTORICAL[kind])
    children = [path for path in sorted(TARGET.iterdir())] if TARGET.is_dir() and not TARGET.is_symlink() else []
    classified = set()
    totals = {}
    staging = [path for path in children if re.fullmatch(r"\.(?:appimage|package)\.[A-Za-z0-9]+", path.name)]
    for kind, names in paths.items():
        selected = [p for p in children if p.name in names or (
            kind == "coverage" and (p.suffix in {".profraw", ".profdata"} or p.name.startswith("coverage-native-libs."))
        ) or (
            kind == "packaging" and (p.name in {"appimage-tools", "appimage-build-info.txt", "native-build-info.txt",
                                                "release.json"} or p.name.endswith((".AppImage", ".tar.gz", ".sha256")))
        )]
        classified.update(selected)
        totals[kind] = measure(*selected)
    return {
        "disk_free_bytes": disk.f_bavail * disk.f_frsize,
        "disk_used_bytes": (disk.f_blocks - disk.f_bfree) * disk.f_frsize,
        "project_size_bytes": measure(ROOT),
        "target_size_bytes": measure(TARGET) if os.path.lexists(TARGET) else 0,
        **{f"{kind}_bytes": size for kind, size in totals.items()},
        "temporary_bytes": measure(*staging),
        "other_target_bytes": measure(*(set(children) - classified - set(staging))),
    }


def public_cli(argv):
    commands = ["./scripts/clean.sh --" + kind + " --dry-run" for kind in RUNS]
    parser = argparse.ArgumentParser(description=__doc__, epilog="Sem argumentos, só diagnostica e exibe ajuda.")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--status", action="store_true", help="inventário e potencial de recuperação")
    for kind in RUNS:
        modes.add_argument("--" + kind, dest="kind", action="store_const", const=kind)
    parser.add_argument("--dry-run", action="store_true", help="simula a limpeza")
    parser.add_argument("--json", action="store_true", help="emite diagnóstico estruturado")
    args = parser.parse_args(argv)
    if (args.dry_run and not args.kind) or (args.json and args.kind):
        parser.error("use --dry-run com uma categoria e --json com --status")
    rows = scan([args.kind] if args.kind else RUNS, args.kind and not args.dry_run, mounts())
    for kind in ([args.kind] if args.kind else RUNS):
        for name in HISTORICAL[kind]:
            path = TARGET / name
            if os.path.lexists(path):
                rows.append((path, measure(path), "preservado", "artefato legado sem marcador"))
    if not args.kind:
        totals = inventory()
        totals["recoverable_bytes"] = sum(size for _, size, state, _ in rows if state == "elegível")
    if args.json:
        print(json.dumps({"schema_version": 1, "mode": "storage", "storage": totals,
                          "artifacts": [{"path": str(p.relative_to(ROOT)), "bytes": size,
                                         "status": state, "reason": reason} for p, size, state, reason in rows],
                          "commands": commands}, ensure_ascii=False))
        return
    if not args.kind:
        names = ("Espaço livre", "Espaço usado", "Projeto", "target/", "Debug", "Release",
                 "Cobertura", "Jornadas", "Empacotamento", "Staging temporário",
                 "Outros itens em target/", "Potencialmente recuperável")
        for name, size in zip(names, totals.values(), strict=True):
            print(f"{name:<28} {size:>15,} bytes")
    for path, size, state, reason in rows:
        volume = "indisponível" if size is None else f"{size:,} bytes"
        print(f"{state:<10} {volume:>21}  {path.relative_to(ROOT)}  ({reason})")
    print("Preservados: coverage/, target/debug, target/release, target/doc, ferramentas e pacotes finais.")
    if not args.kind:
        for command in commands:
            print(command)
    if not argv:
        parser.print_help()


def main(argv):
    if argv[:1] == ["new"]:
        new_run(argv[1])
    elif argv[:1] == ["check"]:
        run = run_path(argv[1], argv[2])
        safe_dir(run, mounts())
        regular(run / "lock")
        print(run)
    elif argv[:1] == ["complete"]:
        complete(argv[1], argv[2], argv[3], argv[4] == "keep")
    elif argv[:1] == ["public"]:
        public_cli(argv[1:])
    else:
        raise ValueError("use scripts/clean.sh --help")


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"Artefatos do InstallApps: {error}") from None
