"""Normalize Codex usage evidence without starting a Codex process."""
from datetime import datetime, timedelta, timezone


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
    result = {"remaining_before": first["remaining"] if first else None,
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
    if before["limit_id"] != after["limit_id"] or first["window_minutes"] != last["window_minutes"]:
        result["issue"] = "limit_changed"
    elif start > end:
        result["issue"] = "observations_out_of_order"
    elif reset_start and (end >= reset_start or (reset_end and reset_start != reset_end)):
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
