#!/usr/bin/env python3
"""Registre e compare evidências locais de desenvolvimento do InstallApps."""
import argparse
import collections
import fcntl
import hashlib
import json
import os
import re
import statistics
import subprocess
import sys
import tempfile
from contextlib import contextmanager
from datetime import datetime, timezone
from pathlib import Path

import codex_usage

VERSION = 1
MAX_JSON_BYTES = 4 * 1024 * 1024
ROOT = Path(__file__).resolve().parents[1]
KINDS = (
    "documentação", "correção", "implementação", "refatoração", "arquitetura",
    "testes", "infraestrutura", "investigação",
)
IDENTIFIER = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,79}\Z")
PRIVATE = re.compile(
    r"(?i)(?:-----BEGIN |\bbearer\s|(?:password|passwd|secret|api[_-]?key|"
    r"authorization|(?:access[_-]?)?token)\s*[:=]|(?:sk-[a-z0-9_-]{12,}|gh[pousr]_[a-z0-9_]{12,})|"
    r"(?:^|[\s(:=])~?/(?!/)[^\s]+|[a-z]:[\\/]|\w+://|[\x00-\x1f\x7f])"
)


def label(value):
    if not IDENTIFIER.fullmatch(value) or PRIVATE.search(value):
        raise argparse.ArgumentTypeError("use um identificador local curto (letras ASCII, números, . _ -)")
    return value


def note(value):
    if not isinstance(value, str) or not value.strip() or len(value) > 240 or PRIVATE.search(value):
        raise ValueError("texto inválido: use um resumo curto sem caminhos absolutos nem dados privados")
    return value


def read_json(path):
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError("chave JSON duplicada")
            result[key] = value
        return result

    if path.stat().st_size > MAX_JSON_BYTES:
        raise ValueError("arquivo JSON excede 4 MiB")
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique)


def atomic_json(path, data):
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(
            mode="w", encoding="utf-8", dir=path.parent, prefix=".pending-", delete=False
        ) as output:
            temporary = Path(output.name)
            json.dump(data, output, ensure_ascii=False, indent=2, allow_nan=False)
            output.write("\n")
            output.flush()
            if output.tell() > MAX_JSON_BYTES:
                raise ValueError("relatório excede 4 MiB")
            os.fsync(output.fileno())
        os.replace(temporary, path)
        directory = os.open(path.parent, os.O_DIRECTORY)
        try:
            os.fsync(directory)
        finally:
            os.close(directory)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


@contextmanager
def locked(directory):
    if directory.is_symlink() or directory.parent.is_symlink():
        raise ValueError("o diretório de métricas deve ficar no checkout")
    directory.mkdir(mode=0o700, parents=True, exist_ok=True)
    descriptor = os.open(directory / ".lock", os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    with os.fdopen(descriptor, "rb") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        yield


def now():
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def elapsed(start, end):
    seconds = (datetime.fromisoformat(end) - datetime.fromisoformat(start)).total_seconds()
    return int(seconds) if seconds >= 0 else None


def git(repo, *args):
    try:
        result = subprocess.run(
            ["git", "-C", str(repo), *args], capture_output=True, check=False,
            text=True, encoding="utf-8", errors="replace", timeout=15,
        )
        return result.stdout if result.returncode == 0 else None
    except (OSError, subprocess.TimeoutExpired):
        return None


def relative_name(path):
    private_parts = {".env", ".netrc", ".npmrc", ".git-credentials", "id_rsa", "id_ed25519"}
    if (PRIVATE.search(path) or path.startswith("/") or "\\" in path or len(path) > 240
            or any(part in private_parts or part.startswith(".env.")
                   or part.lower().endswith((".pem", ".key", ".p12")) for part in path.split("/"))):
        return None
    return path


def snapshot(repo):
    head = git(repo, "rev-parse", "--verify", "HEAD")
    branch = git(repo, "symbolic-ref", "--quiet", "--short", "HEAD")
    status = git(repo, "status", "--porcelain=v1", "-z", "--no-renames", "--untracked-files=all")
    return {
        "provenance": "measured" if status is not None else "unavailable",
        "source": "Git",
        "reason": None if status is not None else "Git ou checkout indisponível",
        "head": head.strip() if head else None,
        "branch": relative_name(branch.strip()) if branch else None,
        "changes": [
            {"status": entry[:2], "path": relative_name(entry[3:])}
            for entry in status.split("\0") if entry
        ] if status is not None else None,
    }


def version(repo, executable, *args):
    if executable == "git":
        result = git(repo, *args)
    else:
        try:
            result = subprocess.check_output(
                [executable, *args], stderr=subprocess.DEVNULL, text=True, timeout=3,
            )
        except (OSError, subprocess.SubprocessError):
            result = None
    result = result.strip() if result else None
    return result if result and re.fullmatch(r"[\w. +()-]{1,100}", result) else None


def group(provenance, source, value=None, reason=None):
    return dict(provenance=provenance, source=source, value=value, reason=reason)


def new_task(args, repo, stamp):
    if args.category is None or args.complexity is None or args.criterion is None or not args.objective:
        raise ValueError("a primeira sessão exige categoria, complexidade, critério e objetivo")
    return {
        "schema_version": VERSION, "task": args.task, "stage": args.stage,
        "classification": group("reported", "classificação inicial", {
            "category": args.category, "complexity": args.complexity, "criterion": note(args.criterion),
            "objectives": [note(item) for item in args.objective],
        }),
        "tools": group("measured", "versões locais", {
            "metrics": str(VERSION), "python": sys.version.split()[0],
            "git": version(repo, "git", "--version"), "codex": version(repo, "codex", "--version"),
        }),
        "started_at": stamp, "ended_at": None, "duration_seconds": None, "state": "running",
        "resumptions": 0, "git_initial": snapshot(repo), "git_final": None,
        "sessions": {}, "evidence": {}, "feedback": {},
    }


def start(task, args, repo):
    stamp = now()
    if task is None:
        task = new_task(args, repo, stamp)
    elif any((args.category, args.complexity, args.criterion, args.objective, args.stage)):
        initial = task["classification"]["value"]
        if (args.session != next(iter(task["sessions"]))
                or (args.category, args.complexity, args.criterion, args.objective, args.stage)
                != (initial["category"], initial["complexity"], initial["criterion"],
                    initial["objectives"], task["stage"])):
            raise ValueError("a classificação inicial é imutável; registre mudança de escopo como evidência")
    if args.session in task["sessions"]:
        return task
    if task["ended_at"]:
        raise ValueError("tarefa encerrada; use feedback para avaliação posterior")
    for session in task["sessions"].values():
        if session["state"] == "running":
            session["state"] = "interrupted"
    task["resumptions"] = len(task["sessions"])
    task["state"] = "running"
    task["git_final"] = None
    task["sessions"][args.session] = {
        "started_at": stamp, "ended_at": None, "duration_seconds": None,
        "state": "running", "git_initial": task["git_initial"] if not task["resumptions"] else snapshot(repo),
        "git_final": None,
    }
    return task


def parser():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--repo", type=Path, default=ROOT, help="checkout usado para Git e .codex/metrics")
    commands = cli.add_subparsers(dest="command", required=True)
    for name in ("start", "status", "finish", "report", "compare", "feedback", "quota", "collect"):
        command = commands.add_parser(name)
        command.add_argument("--format", choices=("json", "markdown", "summary"), default="json")
        if name == "compare":
            command.add_argument("selection", nargs="+", help="identificadores no formato tarefa[/sessão]")
            continue
        command.add_argument("task", type=label)
        if name in ("start", "finish", "quota", "collect"):
            command.add_argument("--session", type=label, required=True)
        elif name in ("status", "report"):
            command.add_argument("--session", type=label)
        if name in ("start", "status", "finish", "feedback"):
            command.add_argument("--evidence", type=Path, help="arquivo JSON com evidências selecionadas")
        if name in ("status", "finish"):
            command.add_argument("--coverage-summary", type=Path)
            command.add_argument("--coverage-id", type=label, default="coverage")
        if name in ("start", "finish"):
            command.add_argument("--capture-rollout", action="store_true")
        if name == "start":
            command.add_argument("--stage", type=label)
            command.add_argument("--category", choices=KINDS)
            command.add_argument("--complexity", type=int, choices=range(1, 6))
            command.add_argument("--criterion")
            command.add_argument("--objective", action="append")
        if name == "finish":
            command.add_argument("--state", choices=("completed", "blocked", "interrupted", "abandoned"),
                                 default="completed")
            command.add_argument("--commit", action="append", default=[])
        if name == "collect":
            command.add_argument("--source", choices=("rollout", "exec"), default="rollout")
            command.add_argument("--phase", choices=("before", "after"))
            command.add_argument("--thread", type=label)
            command.add_argument("--input", type=Path)
            command.add_argument("--agent", type=label)
            command.add_argument("--model", type=label)
            command.add_argument("--effort", type=label)
        if name == "quota":
            command.add_argument("--phase", choices=("before", "after"), required=True)
            for window in codex_usage.WINDOWS:
                option = "--" + window.replace("_", "-")
                command.add_argument(option, type=float)
                command.add_argument(option + "-reset-at")
            command.add_argument("--observed-at")
            command.add_argument("--limit-id", type=label, default="codex")
            command.add_argument("--model", type=label)
            command.add_argument("--effort", type=label)
            command.add_argument("--concurrent-sessions", action=argparse.BooleanOptionalAction, default=None)
        if name == "feedback":
            command.add_argument("--id", type=label, required=True)
    return cli


def load(directory, task, optional=False):
    path = directory / (task + ".json")
    if path.is_symlink():
        raise ValueError("o relatório deve ser um arquivo local")
    if not path.exists() and optional:
        return None
    if not path.exists():
        raise ValueError("tarefa desconhecida")
    data = read_json(path)
    validate(data, SCHEMA["report"])
    if not isinstance(data, dict) or data.get("schema_version") != VERSION or data.get("task") != task:
        raise ValueError("relatório incompatível")
    return data


def finish(task, args, session):
    if session["ended_at"] is not None:
        if session["state"] != args.state:
            raise ValueError("a sessão já foi finalizada com outro estado")
        return
    if session["state"] != "running":
        raise ValueError("a sessão já foi substituída por uma retomada")
    stamp = now()
    final = snapshot(args.repo)
    changes = git_changes(args.repo, args.commit, final["head"], task["git_initial"]["head"])
    other_commits = {
        commit for other in task["sessions"].values()
        for commit in ((other.get("commits") or {}).get("value") or {}).get("commits", [])
    }
    if changes["value"] and other_commits.intersection(changes["value"]["commits"]):
        raise ValueError("commit já atribuído a outra sessão da tarefa")
    session["commits"] = changes
    session.update(state=args.state, ended_at=stamp, duration_seconds=elapsed(session["started_at"], stamp),
                   git_final=final)
    task.update(state=args.state, git_final=final)
    if args.state not in ("interrupted", "blocked"):
        task.update(ended_at=stamp, duration_seconds=elapsed(task["started_at"], stamp))


COUNTERS = ("calls", "input_tokens", "cached_input_tokens", "output_tokens",
            "reasoning_output_tokens", "turns", "compactions")
SCHEMA = None


def validate(value, schema):
    """Validate the small subset used in metrics.schema.json."""
    if "$ref" in schema:
        validate(value, SCHEMA[schema["$ref"].split("/")[-1]])
        return
    if "anyOf" in schema:
        for option in schema["anyOf"]:
            try:
                validate(value, option)
                return
            except ValueError:
                pass
        raise ValueError("valor incompatível com o esquema de métricas")
    if "enum" in schema:
        if not any(type(value) is type(item) and value == item for item in schema["enum"]):
            raise ValueError("valor fora das opções do esquema de métricas")
        return
    kind = schema["type"]
    if kind == "number":
        if type(value) not in (int, float) or not schema["minimum"] <= value <= schema["maximum"]:
            raise ValueError("percentual fora dos limites de 0 a 100")
        return
    if type(value) is not {"object": dict, "array": list, "string": str,
                           "integer": int, "boolean": bool, "null": type(None)}[kind]:
        raise ValueError("tipo incompatível com o esquema de métricas")
    if kind == "object":
        properties = schema.get("properties", {})
        if set(schema.get("required", ())) - value.keys():
            raise ValueError("dados obrigatórios ausentes")
        for key, item in value.items():
            spec = properties.get(key, schema["additionalProperties"])
            if spec is False:
                raise ValueError("campo desconhecido no esquema de métricas")
            if "propertyNames" in schema:
                validate(key, schema["propertyNames"])
            validate(item, spec)
    elif kind == "array":
        for item in value:
            validate(item, schema["items"])
    elif kind == "string":
        if schema.get("format") == "date-time":
            codex_usage.timestamp(value)
        if "pattern" in schema and not re.fullmatch(schema["pattern"], value):
            raise ValueError("formato de texto incompatível com o esquema de métricas")
        if not schema.get("minLength", 0) <= len(value) <= schema.get("maxLength", 240):
            raise ValueError("tamanho de texto incompatível com o esquema de métricas")
    elif kind == "integer" and not schema.get("minimum", value) <= value <= schema.get("maximum", value):
        raise ValueError("número fora dos limites do esquema de métricas")


def safe_input(value):
    if isinstance(value, dict):
        for key, item in value.items():
            note(key)
            safe_input(item)
    elif isinstance(value, list):
        for item in value:
            safe_input(item)
    elif isinstance(value, str):
        note(value)


def check_counters(counters):
    for subset, total in (("cached_input_tokens", "input_tokens"),
                          ("reasoning_output_tokens", "output_tokens")):
        a, b = counters.get(subset), counters.get(total)
        if a is not None and b is not None and a > b:
            raise ValueError("subconjunto de tokens maior que seu total")


def selected(task, kind, session=None):
    return {
        key: row for key, row in task["evidence"].get(kind, {}).items()
        if session is None or row["session"] == session
    }


def add_evidence(task, session, evidence, initial=False):
    validate(evidence, SCHEMA["evidenceInput"])
    safe_input(evidence)
    for kind, rows in evidence.items():
        for key, incoming in rows.items():
            records = task["evidence"].setdefault(kind, {})
            previous = records.get(key)
            if previous:
                if incoming != {field: value for field, value in previous.items() if field != "session"}:
                    raise ValueError("identificador de evidência já associado a outro valor")
                if previous["session"] != session and not (
                    kind == "usage" and incoming["value"] and incoming["value"]["mode"] == "event"
                ):
                    raise ValueError("identificador de evidência já usado em outra sessão")
                continue
            if task["sessions"][session]["state"] != "running" and kind != "quota":
                raise ValueError("a sessão já foi encerrada")
            provenance, value = incoming["provenance"], incoming["value"]
            absent = provenance in ("unavailable", "not_applicable")
            if absent != (value is None) or (
                (absent or provenance == "estimated") and not incoming.get("reason")
            ):
                raise ValueError("informe valor ou motivo compatível com a procedência")
            if kind == "baseline" and not initial:
                raise ValueError("capture a referência acumulada ao iniciar a sessão")
            if value is not None and kind in ("usage", "baseline"):
                check_counters(value["counters"])
                for other_kind in ("usage", "baseline"):
                    for row in selected(task, other_kind).values():
                        other = row["value"]
                        if not other or other["stream"] != value["stream"]:
                            continue
                        if other["agent"] != value["agent"] or (
                            kind == other_kind == "usage" and other["mode"] != value["mode"]
                        ) or (kind != other_kind and "event" in (other.get("mode"), value.get("mode"))):
                            raise ValueError("fluxo de telemetria com atribuição ou modo incompatível")
                        if row["session"] == session and kind == other_kind and value.get("mode") != "event":
                            raise ValueError("use uma única referência ou medição acumulada por fluxo e sessão")
            if kind == "quota":
                for name, minutes in codex_usage.WINDOWS.items():
                    window = value[name]
                    if window and window["window_minutes"] != minutes:
                        raise ValueError("duração incompatível com a janela de franquia")
                    if window and "used_percent" in window and abs(
                        window["remaining"] + window["used_percent"] - 100
                    ) > 1e-9:
                        raise ValueError("percentuais usado e restante incompatíveis")
            if value is not None and kind == "coverage":
                if any(row["covered"] > row["found"] for row in value.get("components", {}).values()):
                    raise ValueError("cobertura superior ao total medido")
            records[key] = {**incoming, "session": session}


def git_changes(repo, commits, end, initial):
    if not commits:
        return group("unavailable", "Git", reason="commits da tarefa não declarados")
    if not end:
        raise ValueError("HEAD indisponível para verificar commits")
    revisions = []
    files = {}
    for supplied in commits:
        if not re.fullmatch(r"[0-9a-f]{7,64}", supplied):
            raise ValueError("identifique os commits por hash Git")
        result = git(repo, "rev-parse", "--verify", supplied + "^{commit}")
        if result is None:
            raise ValueError("commit inexistente ou ambíguo")
        commit = result.strip()
        if git(repo, "merge-base", "--is-ancestor", commit, end) is None:
            raise ValueError("commit declarado fora do histórico do HEAD final")
        if initial and git(repo, "merge-base", "--is-ancestor", commit, initial) is not None:
            raise ValueError("commit declarado já existia no HEAD inicial")
        if commit in revisions:
            continue
        revisions.append(commit)
        result = git(repo, "diff-tree", "--root", "--no-commit-id", "--numstat", "-z",
                     "--no-renames", "-r", "--diff-merges=first-parent", commit)
        if result is None:
            raise ValueError("não foi possível ler o diff do commit")
        for entry in filter(None, result.split("\0")):
            added, removed, path = entry.split("\t", 2)
            top = path.split("/")[0]
            category = top if top in ("core", "infra", "desktop", "scripts", "docs", "data") else "other"
            if top == ".github":
                category = "ci"
            row = files.setdefault(path, dict(path=relative_name(path), category=category,
                                              added=0, removed=0, binary_changes=0))
            if added == "-":
                row["binary_changes"] += 1
            else:
                row["added"] += int(added)
                row["removed"] += int(removed)
    return group("measured", "Git (commits declarados)", {"commits": revisions, "files": list(files.values())})


def coverage_summary(args, evidence):
    if not args.coverage_summary:
        return
    records = evidence.get("coverage", {})
    component = records.get(args.coverage_id)
    if not component or not component.get("value"):
        raise ValueError("a importação requer a evidência de cobertura indicada por --coverage-id")
    lines = {}
    with args.coverage_summary.open(encoding="utf-8") as summary:
        for line in summary:
            match = re.fullmatch(r"(core|infra|desktop|workspace|other) (\d+)/(\d+) "
                                 r"\d+\.\d+% mínimo \d+% objetivo \d+% (?:atingido|abaixo)\n?", line)
            if match:
                name, covered, found = match.groups()
                count = {"covered": int(covered), "found": int(found)}
                if name in lines and lines[name] != count:
                    raise ValueError("totais conflitantes no resumo de cobertura")
                lines[name] = count
    if not lines or "components" in component["value"]:
        raise ValueError("o resumo de cobertura deve fornecer os totais por camada")
    component["value"]["components"] = lines
    component["provenance"] = "measured"


def counters_delta(first, last):
    delta = {}
    for field in COUNTERS:
        a, b = first.get(field), last.get(field)
        if a is not None and b is not None and b < a:
            return {}, "reinicialização ou inversão observada no contador"
        delta[field] = b - a if a is not None and b is not None else None
    try:
        check_counters(delta)
    except ValueError:
        return {}, "subconjuntos inválidos após subtração"
    return delta, None


def sum_known(values):
    values = list(values)
    return sum(values) if values and None not in values else None


def ratio(numerator, denominator):
    return numerator / denominator if numerator is not None and denominator else None


def agent_usage(task, session, earlier):
    agents, settings = {}, {}
    for record in selected(task, "agent", session).values():
        if record["value"]:
            value = record["value"]
            agents[value["agent"]] = (value, record["provenance"])
            settings.setdefault(value["agent"], []).append(value)
    samples = {}
    for record in selected(task, "usage", session).values():
        value = record["value"]
        if not value:
            continue
        identity = value["agent"]
        agents.setdefault(identity, (value, "unavailable"))
        counters, reason = value["counters"], None
        provenance = record["provenance"]
        if value["mode"] == "cumulative":
            baseline = next((row for row in selected(task, "baseline", session).values()
                             if row["value"] and row["value"]["stream"] == value["stream"]), None)
            if baseline and provenance in ("measured", "derived", "reported") and baseline["provenance"] in (
                "measured", "derived", "reported"
            ):
                counters, reason = counters_delta(baseline["value"]["counters"], counters)
                if "counter_reset" in value.get("issues", []):
                    reason = "reinicialização dentro do intervalo observado"
                elif "events_out_of_order" in value.get("issues", []):
                    reason = "eventos fora de ordem no intervalo observado"
                for row in earlier:
                    previous = row["value"]
                    if previous["mode"] == "cumulative" and previous["stream"] == value["stream"]:
                        _, issue = counters_delta(previous["counters"], baseline["value"]["counters"])
                        if (baseline["value"].get("capture") and previous.get("capture")
                                and baseline["value"]["capture"]["position"] < previous["capture"]["position"]):
                            issue = "sobreposição de intervalos"
                        if issue:
                            counters, reason = {}, "sobreposição ou troca de época sem novo identificador de fluxo"
                provenance = "reported" if "reported" in (provenance, baseline["provenance"]) else "derived"
            else:
                counters, reason = {}, "referência inicial verificável ausente"
        samples.setdefault(identity, []).append({
            "counters": counters, "reason": reason, "provenance": provenance, "source": record["source"],
            "duration_seconds": value.get("duration_seconds"), "limit": value.get("limit"),
            **{field: value.get(field) for field in ("context_window", "models", "efforts", "issues")},

        })

    summary = {}
    for identity, (agent, agent_provenance) in agents.items():
        records = samples.get(identity, [])
        counters = {field: sum_known(row["counters"].get(field) for row in records) for field in COUNTERS}
        total, cached = counters["input_tokens"], counters["cached_input_tokens"]
        counters["uncached_input_tokens"] = total - cached if total is not None and cached is not None else None
        counters["total_tokens"] = sum_known(counters[key] for key in ("input_tokens", "output_tokens"))
        issues = sorted({issue for row in records for issue in row["issues"] or ()})
        configuration = {}
        for field, plural in (("model", "models"), ("effort", "efforts")):
            recorded = sorted({item for row in records for item in row[plural] or ()})
            declared = settings.get(identity, [])
            declared_values = sorted({config[field] for config in declared if config.get(field)})
            configuration[field] = ", ".join(recorded or declared_values) or None
        summary[identity] = {
            **configuration, "identity_provenance": (
                "measured" if any(row["models"] or row["efforts"] for row in records) else agent_provenance
            ),
            "issues": issues,
            "telemetry_completeness": ("unavailable" if all(value is None for value in counters.values())
                                       else "partial" if issues or None in counters.values() else "complete"),
            "totals": counters, "samples": records,
            "reason": "dados ausentes para um ou mais contadores" if None in counters.values() else None,
        }
    return group("derived" if summary else "unavailable", "evidências de agentes da sessão",
                 summary or None, None if summary else "nenhum agente ou consumo observado")


def collect_rollout(task, args):
    thread = args.thread or os.environ.get("CODEX_THREAD_ID")
    source = "rollout experimental Codex " + codex_usage.ROLLOUT_VERSION
    key = hashlib.sha256(f"{args.session}/{thread}".encode()).hexdigest()
    kind = "baseline" if args.phase == "before" else "usage"
    if key in selected(task, kind, args.session):
        return
    path = codex_usage.rollout_path(thread)
    baseline = selected(task, "baseline", args.session).get(key)
    if kind == "usage" and baseline is None:
        raise ValueError("referência inicial ausente para essa sessão e thread")
    if any(row["session"] == args.session and (row["value"] or {}).get("capture")
           for row in selected(task, kind).values()):
        raise ValueError("a sessão já está vinculada a outra captura interativa")
    boundary = baseline["value"]["capture"] if baseline else None
    previous_ends = [row["value"]["capture"] for row in selected(task, "usage").values()
                     if row["value"] and row["value"]["stream"] == thread and row["value"].get("capture")]
    previous_end = max(previous_ends, key=lambda capture: capture["position"], default=None)
    snapshot = codex_usage.rollout_snapshot(path, thread, args.repo, boundary, previous_end)
    value = {"agent": "root", "stream": thread, "counters": snapshot["counters"],
             "capture": snapshot["capture"]}
    if kind == "baseline":
        if any(row["value"] and row["value"]["stream"] == thread and row["session"] != args.session
               and old_key not in selected(task, "usage")
               for old_key, row in selected(task, "baseline").items()):
            # An interrupted interval has no end. A new baseline starts after it.
            value["incomplete_previous_interval"] = True
    else:
        value.update(mode="cumulative", **{field: snapshot[field] for field in (
            "context_window", "models", "efforts", "issues"
        )})
        if baseline["value"].get("incomplete_previous_interval"):
            value["issues"].append("previous_interval_open")
        if datetime.fromisoformat(baseline["value"]["observed_at"]) > datetime.fromisoformat(
            task["sessions"][args.session]["started_at"]
        ):
            value["issues"].append("late_baseline")
    value["observed_at"] = now()
    evidence = {kind: {key: group("measured", source, value)}}
    if snapshot["quota"]:
        evidence["quota"] = {args.phase + "-" + key: group("measured", source, {
            **snapshot["quota"], "phase": args.phase,
        })}
    add_evidence(task, args.session, evidence, initial=kind == "baseline")


def collect_exec(task, args):
    if args.input is None or args.phase is not None or args.thread is not None:
        raise ValueError("use collect --source exec --input ARQUIVO")
    thread, counters, issues = codex_usage.exec_snapshot(args.input)
    label(thread)
    key = "exec-" + hashlib.sha256(thread.encode()).hexdigest()
    agent = args.agent or "root"
    value = {"agent": agent, "stream": thread, "mode": "event", "counters": counters,
             "issues": issues}
    evidence = {"usage": {key: group("measured", "Codex exec JSON", value)}}
    if args.model or args.effort:
        evidence["agent"] = {key: group("reported", "configuração selecionada na execução", {
            "agent": agent, "model": args.model, "effort": args.effort,
        })}
    add_evidence(task, args.session, evidence)


def collect(task, args):
    if args.source == "exec":
        collect_exec(task, args)
    else:
        if not args.phase or any((args.input, args.agent, args.model, args.effort)):
            raise ValueError("use collect --source rollout --phase before ou after")
        collect_rollout(task, args)


def quota_summary(task, session):
    rows = list(selected(task, "quota", session).values())
    if session is None:
        sessions = list(task["sessions"])
        rows = [row for row in rows if row["session"] == (
            sessions[0] if row["value"]["phase"] == "before" else sessions[-1]
        )]
    result = {}
    for name in codex_usage.WINDOWS:
        pairs = {}
        for row in rows:
            value = row["value"]
            if value and value.get(name):
                pairs.setdefault(row["source"], {})[value["phase"]] = value
        source, phases = max(pairs.items(), key=lambda pair: (len(pair[1]), pair[0] == "observação manual"),
                             default=(None, {}))
        result[name] = {**codex_usage.compare_window(phases.get("before"), phases.get("after"), name),
                        "source": source}
        if (source and source != "observação manual" and len(phases) == 2
                and phases["before"]["observed_at"] == phases["after"]["observed_at"]):
            result[name]["flags"].append("same_observation")
            result[name]["observed_pp"] = None
    return result


def indicators(task, session=None):
    relevant = {}
    earlier = []
    for identity, record in task["sessions"].items():
        usage = agent_usage(task, identity, earlier)
        if session in (None, identity):
            relevant[identity] = usage
        earlier.extend(row for row in selected(task, "usage", identity).values() if row["value"])

    def values(kind):
        return [row["value"] for row in selected(task, kind, session).values() if row["value"] is not None]

    agents = [agent for usage in relevant.values() for agent in (usage["value"] or {}).values()]
    complete_sessions = all(item["value"] for item in relevant.values())
    missing_usage = any(not row["value"] for row in selected(task, "usage", session).values())
    issues = {issue for agent in agents for issue in agent["issues"]}
    incomplete_interval = missing_usage or bool(issues - {"configuration_missing", "compaction_count_unverified"})
    overlapping = any(sample["reason"] and "sobreposição" in sample["reason"]
                      for agent in agents for sample in agent["samples"])
    overlapping |= len(agents) > 1 and any("subagents_untracked" in agent["issues"] for agent in agents)
    fields = (*COUNTERS, "uncached_input_tokens", "total_tokens")
    counters = {
        field: sum_known(agent["totals"][field] for agent in agents)
        if complete_sessions and not incomplete_interval else None
        for field in fields
    }
    observed = {field: sum_known(agent["totals"][field] for agent in agents) if not overlapping else None
                for field in fields}
    completeness = ("unavailable" if all(value is None for value in observed.values())
                    else "partial" if None in counters.values() else "complete")
    tokens = counters["total_tokens"]
    evaluation = values("assessment")
    requirements = evaluation[-1]["requirements"] if evaluation else {}
    completed = sum(row["state"] == "completed" for row in requirements.values())
    rework = sum_known(int(row["reworked"]) if row.get("reworked") is not None else None
                       for row in requirements.values())
    checks = values("check")
    problems = values("problem")
    reviewed = bool(evaluation and evaluation[-1].get("problems_reviewed"))
    feedback = [row["value"] for row in task["feedback"].values()] if session is None else []
    first_attempts = [row["first_attempt"] for row in feedback if row.get("first_attempt") is not None]
    resumed = list(task["sessions"].items())[1:]
    resolved = [record["state"] for key, record in resumed
                if (session in (None, key) and record["state"] != "running")]
    record = task["sessions"][session] if session else task
    dimensions = {
        field: ", ".join(sorted({agent[field] for agent in agents}))
        if complete_sessions and agents and all(agent[field] for agent in agents) else None
        for field in ("model", "effort")
    }
    if not agents or all(set(item["value"] or ()) <= {"root"} for item in relevant.values()):
        for field in dimensions:
            selected_settings = sorted({value[field] for value in values("quota") if value.get(field)})
            if dimensions[field] is None and selected_settings:
                dimensions[field] = ", ".join(selected_settings)
    quota = quota_summary(task, session)
    if session is None and len(relevant) > 1:
        for window in quota.values():
            window["flags"].append("spans_sessions")
    quota_rates = {}
    for name, window in quota.items():
        observed_pp = window["observed_pp"]
        flags = window["flags"]
        comparable = all(flag not in flags for flag in (
            "concurrent_sessions", "concurrency_unknown", "spans_sessions", "reset_unverified", "same_observation",
        ))
        duration = ratio(window["duration_seconds"], 60)
        quota_rates.update({
            f"{name}_account_observed_pp": observed_pp,
            f"{name}_observed_pp": observed_pp if comparable else None,
            f"{name}_observed_pp_per_minute": ratio(observed_pp, duration) if comparable else None,
            f"{name}_observed_pp_per_completed_requirement": ratio(observed_pp, completed) if comparable else None,
        })
    return {
        "selection": task["task"] + ("/" + session if session else ""),
        "category": task["classification"]["value"]["category"],
        "complexity": task["classification"]["value"]["complexity"],
        **dimensions,
        "indicators": group("derived", "relógio UTC e evidências selecionadas", {
            **counters,
            "cache_ratio": ratio(counters["cached_input_tokens"], counters["input_tokens"]),
            "tokens_per_call": ratio(tokens, counters["calls"]),
            "duration_seconds": record["duration_seconds"],
            "tokens_per_minute": ratio(tokens, ratio(record["duration_seconds"], 60)),
            "partial_observed_tokens": observed["total_tokens"] if incomplete_interval else None,
            **quota_rates,
            "tokens_per_completed_requirement": ratio(tokens, completed),
            "completion_ratio": ratio(completed, len(requirements)),
            "rework_ratio": ratio(rework, len(requirements)),
            "first_success_ratio": ratio(sum(first_attempts), len(first_attempts)),
            "feedback_observations": len(feedback) or None,
            "feedback_usability": feedback_median(feedback, "usability"),
            "feedback_adherence": feedback_median(feedback, "adherence"),
            "feedback_regressions": feedback_median(feedback, "regressions"),
            "recovery_ratio": ratio(resolved.count("completed"), len(resolved)),
            "observed_agents": len({key for item in relevant.values() for key in (item["value"] or {})})
            if complete_sessions else None,
            "checks_recorded": len(checks) if checks else None,
            "tests_executed": sum_known(row.get("executed") for row in checks
                                        if any(row.get(key) is not None
                                               for key in ("executed", "passed", "failed", "ignored"))),
            "problem_count": len(problems) if reviewed else None,
            "recurring_problems": sum(bool(item.get("recurrence")) for item in problems) if reviewed else None,
            "active_seconds": sum_known(
                sum_known(row["value"].get("active_seconds") for row in selected(task, "context", key).values()
                          if row["value"] is not None) for key in relevant
            ),
        }),
        "problem_categories": group("derived" if reviewed else "unavailable", "problemas agrupados",
            {kind: sum(value["category"] == kind for value in problems)
             for kind in sorted({value["category"] for value in problems})} if reviewed else None,
            None if reviewed else "revisão de problemas não declarada"),
        "agent_usage": relevant,
        "quota": quota,
        "telemetry": {
            "completeness": completeness,
            "sources": sorted({row["source"] for kind in ("baseline", "usage")
                               for row in selected(task, kind, session).values()}),
            "issues": sorted(issues),
            "overlap_or_uncertain_aggregation": overlapping,
            "observed_counters": observed,
            "observed_cache_ratio": ratio(observed["cached_input_tokens"], observed["input_tokens"]),
            "observed_tokens_per_call": ratio(observed["total_tokens"], observed["calls"]),
            "context_window": next((sample["context_window"] for agent in reversed(agents)
                                    for sample in reversed(agent["samples"])
                                    if sample["context_window"] is not None), None),
            "context_used": None,
        },
    }


def feedback_median(feedback, key):
    values = [row[key] for row in feedback if row.get(key) is not None]
    return statistics.median(values) if values else None


def compare(directory, selections):
    sections = {}
    for selection in dict.fromkeys(selections):
        task_id, delimiter, session = selection.partition("/")
        label(task_id)
        if delimiter:
            label(session)
        task = load(directory, task_id)
        if delimiter and session not in task["sessions"]:
            raise ValueError("sessão desconhecida")
        row = indicators(task, session or None)
        scope = "session" if delimiter else "task"
        dimensions = (scope, row["category"], row["complexity"], row["model"], row["effort"],
                      row["indicators"]["value"]["observed_agents"])
        sections.setdefault(dimensions, []).append(row)
    groups = []
    for (scope, category, complexity, model, effort, agents), rows in sections.items():
        summaries = {}
        for name in rows[0]["indicators"]["value"]:
            observed = [row["indicators"]["value"][name] for row in rows
                        if row["indicators"]["value"][name] is not None]
            summaries[name] = {
                "observed": len(observed), "missing": len(rows) - len(observed),
                "median": statistics.median(observed) if observed else None,
                "min": min(observed) if observed else None, "max": max(observed) if observed else None,
            }
        quota_quality = {}
        for name in codex_usage.WINDOWS:
            samples = [row["quota"][name] for row in rows]
            quota_quality[name] = {
                "issues": dict(sorted(collections.Counter(row["issue"] for row in samples if row["issue"]).items())),
                "flags": dict(sorted(collections.Counter(flag for row in samples for flag in row["flags"]).items())),
            }
        completeness = collections.Counter(row["telemetry"]["completeness"] for row in rows)
        groups.append(dict(scope=scope, category=category, complexity=complexity, model=model, effort=effort,
                           observed_agents=agents, telemetry_completeness=dict(sorted(completeness.items())),
                           quota_quality=quota_quality, sample_size=len(rows),
                           statistics=group("derived", "seleções explícitas", summaries), selections=rows))
    return {"schema_version": VERSION, "groups": groups}


def report(task, session):
    return {
        "schema_version": VERSION,
        "path": f'.codex/metrics/{task["task"]}.json',
        "report": task,
        "summary": indicators(task, session),
        "missing_evidence": {
            kind: group("unavailable", "sessão ou tarefa selecionada", reason="sem evidência registrada")
            for kind in ("context", "assessment", "problem", "coverage", "check")
            if not selected(task, kind, session)
        },
    }


def consumption_markdown(summary):
    telem = summary["telemetry"]
    counters = telem["observed_counters"]
    quality = {"complete": "completa", "partial": "parcial", "unavailable": "indisponível"}

    def shown(value):
        return "indisponível" if value is None else str(value)

    rows = [
        ("Modelo registrado", summary["model"]), ("Esforço registrado", summary["effort"]),
        ("Duração em segundos", summary["indicators"]["value"]["duration_seconds"]),
        ("Chamadas", counters["calls"]), ("Turnos concluídos", counters["turns"]),
        ("Compactações", counters["compactions"]), ("Entrada", counters["input_tokens"]),
        ("Entrada em cache", counters["cached_input_tokens"]),
        ("Entrada sem cache", counters["uncached_input_tokens"]), ("Saída", counters["output_tokens"]),
        ("Raciocínio na saída", counters["reasoning_output_tokens"]), ("Total observado", counters["total_tokens"]),
        ("Aproveitamento do cache", None if telem["observed_cache_ratio"] is None
         else f'{telem["observed_cache_ratio"]:.1%}'),
        ("Fonte", ", ".join(telem["sources"]) or None),
        ("Completude", quality[telem["completeness"]]),
    ]
    for window, title in (("five_hour", "Franquia 5h"), ("weekly", "Franquia semanal")):
        observation = summary["quota"][window]
        before, after = (observation[f"remaining_{phase}"] for phase in ("before", "after"))
        if before is None and after is None:
            rows.append((title, None))
            continue
        pp = observation["observed_pp"]
        issues = [observation["issue"]] if observation["issue"] else []
        issues.extend(observation["flags"])
        changes = f" · {pp:g} p.p. na conta" if pp is not None else ""
        warnings = " · " + ", ".join(QUOTA_MESSAGES[item] for item in issues) if issues else ""
        rows.append((title, f"{shown(before)} → {shown(after)}%{changes}{warnings}"))
    lines = ["", "## Consumo da execução", "", "| Indicador | Observado |", "| --- | --- |"]
    lines.extend(f"| {name} | {shown(value)} |" for name, value in rows)
    agents = [(session, agent, value) for session, item in summary["agent_usage"].items()
              for agent, value in (item["value"] or {}).items()]
    if len(agents) > 1:
        lines.extend(["", "| Sessão | Agente | Modelo | Esforço | Total observado | Completude |",
                      "| --- | --- | --- | --- | ---: | --- |"])
        for session, agent, value in agents:
            lines.append(f"| {session} | {agent} | {shown(value['model'])} | {shown(value['effort'])} | "
                         f"{shown(value['totals']['total_tokens'])} | {quality[value['telemetry_completeness']]} |")
    return lines


QUOTA_MESSAGES = {
    "incomplete": "medição incompleta", "limit_changed": "categoria ou janela alterada",
    "observations_out_of_order": "observações fora de ordem", "reset_detected": "renovação detectada",
    "stale_reset": "renovação desatualizada", "window_elapsed": "janela decorrida",
    "remaining_increased": "franquia restante aumentou", "concurrent_sessions": "sessões simultâneas",
    "concurrency_unknown": "concorrência desconhecida", "reset_unverified": "renovação não verificável",
    "possible_update_delay_or_rounding": "possível atraso ou arredondamento",
    "spans_sessions": "intervalo inclui retomadas", "same_observation": "mesma publicação",
}


def markdown(result, include_evidence=True):
    if "groups" in result:
        lines = ["# Comparação de métricas"]
        for block in result["groups"]:
            quota_notes = []
            for name, data in block["quota_quality"].items():
                label_name = "Franquia 5h" if name == "five_hour" else "Franquia semanal"
                details = ", ".join(f"{QUOTA_MESSAGES[key]} ({count})"
                                    for key, count in {**data["issues"], **data["flags"]}.items())
                if details:
                    quota_notes.append(f"{label_name} · {details}")
            completeness = ", ".join(f"{key} ({count})" for key, count in block["telemetry_completeness"].items())
            count_agents = block["observed_agents"] if block["observed_agents"] is not None else "indisponível"
            lines += ["", f'## {block["category"]} · complexidade {block["complexity"]}',
                      "", f'Modelo {block["model"] or "indisponível"} · esforço {block["effort"] or "indisponível"}',
                      "", f'Amostra de {block["sample_size"]} seleções '
                      f'({"sessões" if block["scope"] == "session" else "tarefas"}).',
                      "", f"Agentes observados {count_agents} · telemetria {completeness}",
                      "", *quota_notes,
                      "", "| Indicador | Observações | Ausentes | Mediana | Mínimo | Máximo |",
                      "| --- | ---: | ---: | ---: | ---: | ---: |"]
            for key, measures in block["statistics"]["value"].items():
                cells = ["—" if value is None else str(value) for value in measures.values()]
                lines.append("| " + " | ".join([key, *cells]) + " |")
        return "\n".join(lines)
    data = result["report"]
    summary = result["summary"]
    _, _, session = summary["selection"].partition("/")
    state = data["sessions"][session]["state"] if session else data["state"]
    lines = [f'# Métricas de {summary["selection"]}', "",
             f'{summary["category"]} · complexidade {summary["complexity"]} · estado {state}',
             "", f'Retomadas registradas na tarefa {data["resumptions"]}. JSON local em `{result["path"]}`.']
    lines += consumption_markdown(summary)
    if include_evidence:
        lines += ["", "| Indicador | Valor |", "| --- | ---: |"]
        lines.extend(f'| {key} | {value if value is not None else "—"} |'
                     for key, value in summary["indicators"]["value"].items())
        lines += ["", "## Evidências", "", "````json", json.dumps(data, ensure_ascii=False, indent=2), "````"]
    return "\n".join(lines)


def run(args):
    directory = args.repo / ".codex" / "metrics"
    with locked(directory):
        if args.command == "compare":
            return compare(directory, args.selection)
        task = load(directory, args.task, optional=args.command == "start")
        command = args.command
        session = getattr(args, "session", None)
        evidence_file = getattr(args, "evidence", None)
        evidence = read_json(evidence_file) if evidence_file else None
        writable = command in ("start", "finish", "feedback", "quota", "collect") or (command == "status" and evidence_file)
        created = False
        if command == "start":
            created = task is None or session not in task["sessions"]
            task = start(task, args, args.repo)
        if session and session not in task["sessions"]:
            raise ValueError("sessão desconhecida")
        if command == "collect":
            collect(task, args)
        elif command == "quota":
            key = args.phase + "-" + hashlib.sha256(session.encode()).hexdigest()
            previous = selected(task, "quota").get(key)
            stamp = previous["value"]["observed_at"] if previous else now()
            value = codex_usage.manual_quota(args, stamp)
            add_evidence(task, session, {"quota": {key: group("reported", "observação manual", value)}})
        elif command == "feedback":
            if not task["ended_at"] or evidence is None:
                raise ValueError("feedback exige tarefa encerrada e arquivo de avaliação")
            validate(evidence, SCHEMA["feedback"])
            safe_input(evidence)
            if not any(value is not None for value in evidence.values()):
                raise ValueError("informe pelo menos um item de feedback")
            previous = task["feedback"].get(args.id)
            if previous and previous["value"] != evidence:
                raise ValueError("identificador de feedback já usado")
            if previous is None:
                task["feedback"][args.id] = {
                    **group("reported", "avaliação humana", evidence), "recorded_at": now(),
                }
        elif evidence_file or getattr(args, "coverage_summary", None):
            if session is None or evidence is None:
                raise ValueError("informe a sessão e o arquivo de evidências")
            validate(evidence, SCHEMA["evidenceInput"])
            if command in ("status", "finish"):
                coverage_summary(args, evidence)
            add_evidence(task, session, evidence, initial=created)
        if getattr(args, "capture_rollout", False) and (command == "finish" or created):
            capture_args = argparse.Namespace(repo=args.repo, session=session, thread=None,
                                             phase="before" if command == "start" else "after")
            try:
                collect_rollout(task, capture_args)
            except (OSError, ValueError, KeyError, RecursionError, argparse.ArgumentTypeError):
                # Explicit collect reports acquisition errors. Optional capture preserves normal start/finish.
                source = "rollout experimental Codex " + codex_usage.ROLLOUT_VERSION
                key = "missing-" + hashlib.sha256(f"{session}/{capture_args.phase}".encode()).hexdigest()
                if task["sessions"][session]["state"] == "running":
                    add_evidence(task, session, {"usage": {key: group(
                        "unavailable", source, reason="captura automática indisponível; use collect para diagnosticar"
                    )}})
        if command == "finish":
            finish(task, args, task["sessions"][session])
        if writable:
            validate(task, SCHEMA["report"])
            atomic_json(directory / (args.task + ".json"), task)
    return report(task, session)


def main():
    global SCHEMA
    cli = parser()
    args = cli.parse_args()
    try:
        SCHEMA = read_json(ROOT / "docs/development/metrics.schema.json")["$defs"]
        result = run(args)
        print(json.dumps(result, ensure_ascii=False, indent=2) if args.format == "json"
              else markdown(result, include_evidence=args.format == "markdown"))
    except (OSError, ValueError, KeyError, RecursionError, argparse.ArgumentTypeError) as error:
        # Arquivos fornecidos podem conter dados privados. Evite imprimir caminhos ou conteúdo.
        message = str(error) if type(error) in (ValueError, argparse.ArgumentTypeError) else "arquivo ou dados inválidos"
        cli.exit(2, f"metrics: {message}\n")


if __name__ == "__main__":
    main()
