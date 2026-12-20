"""Read-only Flatpak probes. Output contains no remote URLs, names or paths."""
import configparser
import ctypes
import json
import os
import platform
import shutil
import subprocess
import sys
import time
from urllib.parse import urlsplit
from pathlib import Path

LIMIT = 32 * 1024 * 1024


def remotes(binary, scope):
    try:
        result = subprocess.run(
            [binary, "remotes", f"--{scope}", "--columns=name,options"],
            stdin=subprocess.DEVNULL, capture_output=True, check=True, timeout=8,
            env={**os.environ, "LC_ALL": "C"},
        )
    except (OSError, subprocess.SubprocessError):
        print(f"flatpak_{scope}_remotes=unavailable")
        return None
    rows = [row.split(b"\t", 1) for row in result.stdout.splitlines() if row]
    print(f"flatpak_{scope}_remotes={len(rows)}")
    print(f"flatpak_{scope}_disabled={sum(b'disabled' in row[-1].split(b',') for row in rows)}")
    return [row[0].decode("utf-8", "replace") for row in rows if b"disabled" not in row[-1].split(b",")]


def local_metadata(names, installation):
    config = configparser.ConfigParser(interpolation=None, strict=False)
    try:
        with (installation / "repo/config").open(encoding="utf-8") as source:
            contents = source.read(512 * 1024 + 1)
        if len(contents) > 512 * 1024:
            raise ValueError
        config.read_string(contents)
    except (OSError, ValueError, configparser.Error):
        print("flatpak_user_config=unavailable")
        return
    untrusted = ineligible = fresh = stale = missing = 0
    for name in names:
        if not name or not name.isascii() or any(c not in "-_.0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz" for c in name) or ".." in name:
            ineligible += 1
            continue
        group = f'remote "{name}"'
        if group not in config:
            ineligible += 1
            continue
        remote = config[group]
        key = installation / "repo" / f"{name}.trustedkeys.gpg"
        try:
            trusted = remote.getboolean("gpg-verify", False) and key.is_file() and not key.is_symlink() and 0 < key.stat().st_size <= 1024 * 1024
        except (OSError, ValueError):
            trusted = False
        if not trusted:
            untrusted += 1
            continue
        try:
            url = urlsplit(remote.get("url", ""))
            refused = ("gpgkeypath", "contenturl", "tls-client-cert-path", "tls-client-key-path", "tls-ca-path")
            eligible = (url.scheme == "https" and url.hostname and url.username is None
                        and not (url.query or url.fragment or remote.getboolean("xa.oci", False)
                                 or remote.getboolean("tls-permissive", False))
                        and not any(key in refused or key.startswith(("xa.authenticator", "verification-", "sign-verify")) for key in remote))
        except ValueError:
            eligible = False
        if not eligible:
            ineligible += 1
            continue
        active = installation / "appstream" / name / platform.machine() / "active"
        try:
            if not any((active / file).is_file() for file in ("appstream.xml", "appstream.xml.gz")):
                raise FileNotFoundError
            if 0 <= time.time() - active.lstat().st_mtime <= 86400:
                fresh += 1
            else:
                stale += 1
        except OSError:
            missing += 1
    print(f"flatpak_missing_gpg_configuration={untrusted}\nflatpak_ineligible_configuration={ineligible}")
    print(f"flatpak_appstream_fresh={fresh}\nflatpak_appstream_stale={stale}\nflatpak_appstream_missing={missing}")


def cache(path):
    try:
        if path.is_symlink() or (path.exists() and not path.is_file()):
            return "invalid"
        with path.open("rb") as source:
            data = source.read(LIMIT + 1)
        if len(data) > LIMIT:
            return "invalid"
        index = json.loads(data)
        if not isinstance(index, dict) or index.get("version") != 1 or index.get("arch") != platform.machine() or not isinstance(index.get("sources"), list):
            return "invalid"
        return "readable"
    except FileNotFoundError:
        return "missing"
    except (ValueError, RecursionError):
        return "invalid"
    except OSError:
        return "unavailable"


def scopes(binary, installation):
    user = remotes(binary, "user")
    system = remotes(binary, "system")
    if user == []:
        print("flatpak_scope=" + ("system-only" if system else "no-enabled-user-remote"))
    if user is not None and system is not None and "flathub" in system and "flathub" not in user:
        print("flathub_scope=system-only")
    if user:
        local_metadata(user, installation)


if __name__ == "__main__":
    binary = shutil.which("flatpak", path="/usr/bin:/bin:/usr/local/bin")
    cli = "missing"
    if binary:
        try:
            with open(binary, "rb") as executable:
                cli = "native" if executable.read(4) == b"\x7fELF" else "wrapper"
        except OSError:
            cli = "unreadable"
    print("flatpak_executable=" + cli)
    try:
        library = ctypes.CDLL("libflatpak.so.0")
        library.flatpak_installation_list_remotes
        library.flatpak_installation_update_appstream_sync
        print("libflatpak=loadable")
    except (OSError, AttributeError):
        print("libflatpak=unavailable")
    if cli == "native":
        scopes(binary, Path(sys.argv[1]) / "flatpak")
    print("flatpak_cache=" + cache(Path(sys.argv[2]) / "installapps" / "flatpak-v1.json"))
