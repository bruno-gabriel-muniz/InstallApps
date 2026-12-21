"""Normalize Codex usage evidence without starting a Codex process."""
import hashlib
import json
import os
import re
import stat
from datetime import datetime, timedelta, timezone
from pathlib import Path


WINDOWS = {"five_hour": 300, "weekly": 10080}


def timestamp(value):
    try:
        parsed = datetime.fromisoformat(value)
        if parsed.utcoffset() is not None and "T" in value:
            return parsed.astimezone(timezone.utc).isoformat()
    except (TypeError, ValueError, OverflowError):
        pass
    raise ValueError("informe data e hora ISO 8601 com fuso")


def manual_quota(args, observed_at):
    result = {
        "phase": args.phase, "observed_at": timestamp(args.observed_at or observed_at),
        "limit_id": args.limit_id, "concurrent_sessions": args.concurrent_sessions,
        "model": args.model, "effort": args.effort,
    }
    for name, minutes in WINDOWS.items():
        percent = getattr(args, name)
        reset = getattr(args, name + "_reset_at")
        if percent is None and reset is not None:
            raise ValueError("informe o percentual da janela com horário de renovação")
        result[name] = None if percent is None else {
            "remaining": percent, "reset_at": timestamp(reset) if reset else None,
            "window_minutes": minutes,
        }
    if all(result[name] is None for name in WINDOWS):
        raise ValueError("informe o percentual de pelo menos uma janela")
    return result


def compare_window(before, after, name):
    first, last = (before or {}).get(name), (after or {}).get(name)
    result = {"duration_seconds": None, "remaining_before": first["remaining"] if first else None,
              "remaining_after": last["remaining"] if last else None,
              "reset_before": first["reset_at"] if first else None,
              "reset_after": last["reset_at"] if last else None,
              "observed_pp": None, "issue": None, "flags": []}
    flags = result["flags"]
    concurrency = [row.get("concurrent_sessions") for row in (before, after) if row]
    if True in concurrency:
        flags.append("concurrent_sessions")
    elif None in concurrency:
        flags.append("concurrency_unknown")
    if not first or not last:
        result["issue"] = "incomplete"
        return result

    start, end = map(datetime.fromisoformat, (before["observed_at"], after["observed_at"]))
    reset_start, reset_end = (datetime.fromisoformat(row["reset_at"]) if row["reset_at"] else None
                              for row in (first, last))
    flags.append("possible_update_delay_or_rounding")
    if end >= start:
        result["duration_seconds"] = (end - start).total_seconds()
    if before["limit_id"] != after["limit_id"] or first["window_minutes"] != last["window_minutes"]:
        result["issue"] = "limit_changed"
    elif start > end:
        result["issue"] = "observations_out_of_order"
    elif reset_start and (start >= reset_start or end >= reset_start or (reset_end and reset_start != reset_end)):
        result["issue"] = "reset_detected"
    elif reset_end and end >= reset_end:
        result["issue"] = "stale_reset"
    elif end - start >= timedelta(minutes=first["window_minutes"]):
        result["issue"] = "window_elapsed"
    elif first["remaining"] < last["remaining"]:
        result["issue"] = "remaining_increased"
    else:
        if not (reset_start and reset_end):
            flags.append("reset_unverified")
        result["observed_pp"] = round(first["remaining"] - last["remaining"], 10)
    return result


# The rollout layout is internal. Only inspected versions may use this adapter.
ROLLOUT_VERSION = "0.179.0"
TOKEN_FIELDS = ("input_tokens", "cached_input_tokens", "output_tokens", "reasoning_output_tokens")
MAX_CAPTURE_BYTES = 64 * 1024 * 1024
MAX_EVENT_BYTES = 8 * 1024 * 1024


def event_rows(path, digest):
    """Read a bounded prefix of a regular file; a writer may still be appending."""
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as capture:
        info = os.fstat(capture.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_size > MAX_CAPTURE_BYTES:
            raise ValueError("captura deve ser um arquivo regular de até 64 MiB")
        position = 0
        while position < info.st_size:
            line = capture.readline(min(MAX_EVENT_BYTES, info.st_size - position) + 1)
            if len(line) > MAX_EVENT_BYTES:
                raise ValueError("evento excede 8 MiB")
            if position + len(line) > info.st_size or not line.endswith(b"\n"):
                raise ValueError("captura truncada ou em gravação; tente novamente")
            position += len(line)
            digest.update(line)
            try:
                row = json.loads(line)
            except (UnicodeError, ValueError, RecursionError):
                raise ValueError("evento JSONL inválido") from None
            if not isinstance(row, dict):
                raise ValueError("evento JSONL incompatível")
            yield position, row
        if position != info.st_size:
            raise ValueError("captura mudou durante a leitura")


def count(value):
    if value is not None and (type(value) is not int or value < 0):
        raise ValueError("contador da fonte inválido")
    return value


def token_counters(data, required):
    if not isinstance(data, dict) or any(data.get(field) is None for field in required):
        raise ValueError("campos de consumo incompletos ou incompatíveis")
    result = {field: count(data.get(field)) for field in TOKEN_FIELDS}
    for subset, total in (("cached_input_tokens", "input_tokens"),
                          ("reasoning_output_tokens", "output_tokens")):
        a, b = result[subset], result[total]
        if a is not None and b is not None and a > b:
            raise ValueError("subconjunto de tokens maior que seu total")
    return result


def rollout_path(thread):
    if not re.fullmatch(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", thread or ""):
        raise ValueError("informe --thread com o ID da sessão ou use CODEX_THREAD_ID")
    root = Path(os.environ.get("CODEX_HOME", Path.home() / ".codex")) / "sessions"
    matches = list(root.glob(f"[0-9][0-9][0-9][0-9]/[0-9][0-9]/[0-9][0-9]/rollout-*-{thread}.jsonl"))
    if len(matches) != 1 or matches[0].is_symlink():
        raise ValueError("registro exclusivo da thread indisponível")
    return matches[0]


def rollout_quota(payload, stamp):
    if not isinstance(payload, dict):
        return None
    limit = payload.get("limit_id")
    if not isinstance(limit, str):
        return None
    windows = {}
    for side in ("primary", "secondary"):
        data = payload.get(side)
        if not isinstance(data, dict):
            continue
        minutes, used, reset = (data.get(key) for key in ("window_minutes", "used_percent", "resets_at"))
        if type(minutes) is not int or minutes not in WINDOWS.values():
            continue
        if type(used) not in (int, float) or not 0 <= used <= 100 or (
            reset is not None and type(reset) is not int
        ):
            raise ValueError("janela de franquia incompatível")
        try:
            reset_at = datetime.fromtimestamp(reset, timezone.utc).isoformat() if reset is not None else None
        except (OverflowError, OSError, ValueError):
            raise ValueError("renovação fora do intervalo suportado") from None
        if minutes in windows:
            raise ValueError("janelas de franquia duplicadas")
        windows[minutes] = dict(remaining=round(100 - used, 10), used_percent=used,
                                window_minutes=minutes, reset_at=reset_at)
    return None if not windows else {
        "limit_id": limit, "observed_at": stamp, "concurrent_sessions": None,
        **{name: windows.get(minutes) for name, minutes in WINDOWS.items()},
    }


def rollout_snapshot(path, thread, repo, boundary=None, previous_end=None):
    digest = hashlib.sha256()
    rows = event_rows(path, digest)
    position, header = next(rows, (0, {}))
    meta = header.get("payload")
    if (header.get("type") != "session_meta" or not isinstance(meta, dict)
            or meta.get("id") != thread or not isinstance(meta.get("cwd"), str)
            or Path(meta["cwd"]).resolve() != repo.resolve()):
        raise ValueError("o registro não pertence à thread e ao checkout selecionados")
    if meta.get("cli_version") != ROLLOUT_VERSION:
        raise ValueError("versão de rollout incompatível")
    if isinstance(meta.get("source"), dict) and "subagent" in meta["source"]:
        raise ValueError("rollout de subagente exige atribuição separada")

    counters, context_window, quota = {}, None, None
    turn_active, configuration, last_stamp = None, (None, None), None
    turns, compact_records, compact_notices, last_offset = set(), set(), set(), position
    configs = set()
    issues = set()
    anchor = boundary or {}
    prior = previous_end or {}
    reached = not anchor or position == anchor["position"]
    prior_verified = not prior or (
        position == prior["position"] and digest.hexdigest() == prior["digest"]
    )
    if anchor and reached and digest.hexdigest() != anchor["digest"]:
        raise ValueError("o prefixo da referência inicial foi alterado")
    for offset, row in rows:
        last_offset = offset
        scoped = reached and bool(anchor)
        kind, payload = row.get("type"), row.get("payload")
        if kind in ("session_meta", "turn_context", "event_msg", "compacted") and not isinstance(payload, dict):
            raise ValueError("estrutura de rollout incompatível")
        if kind == "session_meta":
            if payload.get("id") != thread or (not isinstance(payload.get("cwd"), str) or Path(payload["cwd"]).resolve() != repo.resolve()):
                raise ValueError("metadados de retomada incompatíveis")
            if payload.get("cli_version") != ROLLOUT_VERSION:
                raise ValueError("versão de retomada incompatível")
        if kind == "turn_context":
            cwd = payload.get("cwd")
            if cwd is not None and (not isinstance(cwd, str) or Path(cwd).resolve() != repo.resolve()):
                raise ValueError("a thread contém turnos de outro checkout")
            configuration = (payload.get("model"), payload.get("effort"))
            if any(item is not None and not isinstance(item, str) for item in configuration):
                raise ValueError("configuração de turno incompatível")
            if scoped:
                configs.add(configuration)
        if scoped and isinstance(payload, dict) and (
            kind == "response_item" and payload.get("type") == "function_call"
            and payload.get("name") == "spawn_agent"
            or kind == "event_msg" and payload.get("type") in ("collab_agent_spawn_begin", "collab_agent_spawn_end")
        ):
            issues.add("subagents_untracked")
        if kind == "event_msg":
            event = payload.get("type")
            if event in ("task_started", "task_complete", "turn_aborted", "token_count", "context_compacted"):
                stamp = timestamp(row.get("timestamp"))
                if scoped and last_stamp and datetime.fromisoformat(stamp) < datetime.fromisoformat(last_stamp):
                    issues.add("events_out_of_order")
                last_stamp = stamp
            if event == "task_started":
                turn_active = payload.get("turn_id")
            elif event in ("task_complete", "turn_aborted"):
                turn_id = payload.get("turn_id")
                if not isinstance(turn_id, str) or not turn_id:
                    raise ValueError("identidade de turno ausente")
                if event == "task_complete":
                    turns.add(turn_id)
                if turn_id == turn_active:
                    turn_active = None
            elif event == "context_compacted":
                # The persisted compacted record may describe the same operation.
                identity = payload.get("turn_id") or turn_active
                if identity is not None and not isinstance(identity, str):
                    raise ValueError("identidade de compactação incompatível")
                compact_notices.add((stamp, identity))
            elif event == "token_count":
                info = payload.get("info")
                if info is not None:
                    if not isinstance(info, dict):
                        raise ValueError("estrutura de tokens incompatível")
                    latest = token_counters(info.get("total_token_usage"), TOKEN_FIELDS)
                    raw_total = count(info["total_token_usage"].get("total_tokens"))
                    if raw_total != latest["input_tokens"] + latest["output_tokens"]:
                        raise ValueError("semântica de total de tokens incompatível")
                    if scoped and counters and any(latest[key] < counters[key] for key in TOKEN_FIELDS):
                        issues.add("counter_reset")
                    counters = latest
                    context_window = count(info.get("model_context_window"))
                    if scoped:
                        configs.add(configuration)
                if payload.get("rate_limits") is not None:
                    quota = rollout_quota(payload["rate_limits"], stamp)
        if kind == "compacted":
            compact_records.add(timestamp(row.get("timestamp")))
        if offset == prior.get("position"):
            prior_verified = digest.hexdigest() == prior["digest"]
        if offset == anchor.get("position"):
            if digest.hexdigest() != anchor["digest"]:
                raise ValueError("o prefixo da referência inicial foi alterado")
            reached = True
            if turn_active:
                issues.add("started_mid_turn")

    if not prior_verified:
        raise ValueError("o fim da sessão anterior não corresponde ao registro atual")
    if not reached:
        raise ValueError("referência inicial fora do registro atual")
    if turn_active:
        issues.add("active_turn")
    if not counters:
        issues.add("missing_counters")
    if not anchor:
        issues.add("baseline_only")
    if compact_records and compact_notices:
        issues.add("compaction_count_unverified")
    counters = {**counters, "turns": len(turns),
                "compactions": None if compact_records and compact_notices
                else len(compact_records or compact_notices)}
    if "counter_reset" in issues or "events_out_of_order" in issues:
        counters = dict.fromkeys(counters)
    models = sorted({model for model, _ in configs if model})
    efforts = sorted({effort for _, effort in configs if effort})
    if configs and any(not model or not effort for model, effort in configs):
        issues.add("configuration_missing")
    return {
        "counters": counters, "context_window": context_window,
        "capture": {"position": last_offset, "digest": digest.hexdigest()},
        "models": models, "efforts": efforts, "issues": sorted(issues), "quota": quota,
    }


def exec_snapshot(path):
    """Import an original, single-invocation exec stream with ordered turn markers."""
    thread, pending, last_terminal, complete = None, False, None, []
    required = ("input_tokens", "output_tokens")
    issues = set()
    for _, row in event_rows(path, hashlib.sha256()):
        kind = row.get("type")
        if kind == "thread.started":
            identity = row.get("thread_id")
            if not isinstance(identity, str) or not identity or thread is not None:
                raise ValueError("use uma captura exec original de uma única thread")
            thread = identity
        elif kind == "turn.started":
            if not thread:
                raise ValueError("turno exec sem thread inicial")
            if pending:
                issues.add("missing_turn_completion")
            pending, last_terminal = True, None
        elif kind in ("turn.completed", "turn.failed"):
            usage = row.get("usage")
            if kind == "turn.completed" and usage is not None and not isinstance(usage, dict):
                raise ValueError("uso do turno Exec incompatível")
            counters = token_counters(usage, required) if (
                kind == "turn.completed" and usage and all(usage.get(field) is not None for field in required)
            ) else None
            terminal = (kind, counters)
            if not pending:
                if terminal == last_terminal:
                    continue
                raise ValueError("evento terminal exec fora de ordem ou conflitante")
            pending, last_terminal = False, terminal
            if counters is not None:
                complete.append(counters)
            else:
                issues.add("failed_or_incomplete_turn")
        elif kind == "item.completed":
            item = row.get("item")
            if isinstance(item, dict) and item.get("type") == "collab_tool_call":
                issues.add("subagents_untracked")
        elif kind == "error":
            issues.add("exec_error")
    if pending:
        issues.add("missing_turn_completion")
    if not complete:
        raise ValueError("nenhum turn.completed com uso verificável")
    totals = {}
    for field in TOKEN_FIELDS:
        values = [turn[field] for turn in complete]
        totals[field] = sum(values) if None not in values else None
    totals["turns"] = len(complete)
    return thread, totals, sorted(issues)
