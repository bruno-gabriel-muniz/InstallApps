"""Extract only the expected regular files of an InstallApps native package."""
import re
import sys
import tarfile
from pathlib import Path

DESKTOP = "io.github.installapps.InstallApps"
LIMITS = {
    "installapps": 128 * 1024 * 1024,
    "architecture": 128,
    "SHA256SUMS": 8192,
    f"data/{DESKTOP}.desktop": 16384,
    f"data/{DESKTOP}.svg": 262144,
}


def extract(archive, target, arch):
    prefix = f"installapps-linux-{arch}/"
    seen = set()
    with tarfile.open(archive, "r|gz") as bundle:
        for member in bundle:
            name = member.name.removeprefix(prefix)
            if not member.name.startswith(prefix) or name not in LIMITS:
                if member.name.endswith("/architecture"):
                    raise ValueError(f"pacote de arquitetura incompatível com {arch}")
                continue
            if name in seen or not member.isfile() or not 0 < member.size <= LIMITS[name]:
                raise ValueError(f"entrada inválida no pacote ({name})")
            with (target / name).open("xb") as output:
                output.write(bundle.extractfile(member).read())
            seen.add(name)
    if seen != LIMITS.keys():
        raise ValueError("faltam arquivos obrigatórios no pacote")
    required = seen - {"SHA256SUMS"}
    listed = set()
    for line in (target / "SHA256SUMS").read_text(encoding="ascii").splitlines():
        fields = re.fullmatch(r"[a-f0-9]{64} [ *](.+)", line)
        if not fields or fields[1] not in required or fields[1] in listed:
            raise ValueError("manifesto SHA-256 inválido")
        listed.add(fields[1])
    if listed != required:
        raise ValueError("manifesto SHA-256 incompleto")
    (target / "installapps").chmod(0o700)


def backup(archive, target):
    limits = {str(i): size for i, size in enumerate(
        (256 * 1024 * 1024, 262144, 16384, 8192))}
    with tarfile.open(archive, "r|gz") as bundle:
        for name, limit in limits.items():
            member = bundle.next()
            if member is None or member.name != name or not member.isfile() or not 0 < member.size <= limit:
                raise ValueError("cópia de recuperação inválida")
            with (target / name).open("xb") as output:
                output.write(bundle.extractfile(member).read())
        if bundle.next() is not None:
            raise ValueError("cópia de recuperação inválida")


def semver(version):
    match = re.fullmatch(
        r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
        r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
        r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?",
        version,
    )
    if not match:
        raise ValueError("versão fora do formato SemVer")
    suffix = match[4]
    items = tuple((0, int(item)) if item.isascii() and item.isdigit() else (1, item)
                  for item in suffix.split(".")) if suffix else ()
    return (*map(int, match.groups()[:3]), not suffix, items)


if __name__ == "__main__":
    try:
        if sys.argv[1] == "compare":
            print("older" if semver(sys.argv[2]) < semver(sys.argv[3]) else "current-or-newer")
        elif sys.argv[1] == "backup":
            backup(sys.argv[2], Path(sys.argv[3]))
        else:
            extract(sys.argv[2], Path(sys.argv[3]), sys.argv[4])
    except (OSError, ValueError, tarfile.TarError):
        if sys.argv[1] == "compare":
            sys.exit("Não foi possível comparar as versões.")
        if sys.argv[1] == "backup":
            sys.exit("Cópia de recuperação inválida.")
        sys.exit("Pacote inválido, incompleto ou de arquitetura incompatível.")
