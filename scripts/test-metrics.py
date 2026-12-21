#!/usr/bin/env python3
"""Exercite a CLI de métricas em checkouts e arquivos sintéticos."""
import concurrent.futures
import importlib.util
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).with_name("metrics.py").resolve()


def evidence(value, source="fixture", provenance="measured", **extra):
    return dict(provenance=provenance, source=source, value=value, **extra)


def usage(mode, **counters):
    return evidence(dict(agent="root", stream="root-thread", mode=mode, counters=counters))


class Metrics(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name) / "checkout"
        self.repo.mkdir()
        self.directory = self.repo / ".codex" / "metrics"
        self.report_file = self.directory / "demo.json"

    def cli(self, *args, code=0, raw=False):
        result = subprocess.run([sys.executable, str(SCRIPT), "--repo", str(self.repo), *args],
                                capture_output=True, text=True, timeout=15)
        self.assertEqual(result.returncode, code, result.stderr)
        return result if raw or code else json.loads(result.stdout)

    def start(self, *args):
        return self.cli("start", "demo", "--session", "a", "--category", "infraestrutura",
                        "--complexity", "4", "--criterion", "concorrência",
                        "--objective", "validar relatórios", *args)

    def git(self, *args):
        return subprocess.check_output(["git", "-C", self.repo, *args], stderr=subprocess.PIPE,
                                       text=True).strip()

    def file(self, value):
        descriptor, name = tempfile.mkstemp(dir=self.tmp.name)
        with os.fdopen(descriptor, "w", encoding="utf-8") as output:
            json.dump(value, output)
        return name

    def record(self, value, session="a"):
        return self.cli("status", "demo", "--session", session, "--evidence", self.file(value))

    def test_start_finish_idempotent_and_no_git(self):
        result = self.start()
        self.assertEqual(result["report"]["git_initial"]["provenance"], "unavailable")
        self.assertIsNone(result["report"]["git_initial"]["changes"])
        self.assertEqual(self.start()["report"], result["report"])
        final = self.cli("finish", "demo", "--session", "a")["report"]
        self.assertEqual(final["state"], "completed")
        self.assertIsNotNone(final["duration_seconds"])
        self.assertEqual(final, self.cli("finish", "demo", "--session", "a")["report"])
        self.cli("finish", "demo", "--session", "a", "--state", "interrupted", code=2)
        self.assertEqual(stat.S_IMODE(self.report_file.stat().st_mode), 0o600)
        self.assertEqual(stat.S_IMODE(self.directory.stat().st_mode), 0o700)
        markdown = self.cli("report", "demo", "--format", "markdown", raw=True)
        self.assertIn("Métricas de demo", markdown.stdout)

    def test_resume_and_interrupted_report(self):
        self.start()
        self.assertIsNone(self.cli("report", "demo")["report"]["ended_at"])
        resumed = self.cli("start", "demo", "--session", "b")["report"]
        self.assertEqual(resumed["resumptions"], 1)
        self.assertEqual(resumed["classification"]["value"]["complexity"], 4)
        self.assertEqual(resumed["sessions"]["a"]["state"], "interrupted")
        self.assertIsNone(resumed["sessions"]["a"]["ended_at"])
        self.cli("start", "demo", "--session", "c", "--complexity", "5", code=2)
        self.cli("finish", "demo", "--session", "a", code=2)
        self.cli("finish", "demo", "--session", "b", "--state", "blocked")
        self.cli("start", "demo", "--session", "c")
        result = self.cli("finish", "demo", "--session", "c")
        self.assertEqual(result["report"]["resumptions"], 2)
        self.assertEqual(result["summary"]["indicators"]["value"]["recovery_ratio"], 1)
        self.assertEqual(self.cli("report", "demo")["summary"]["indicators"]["value"]["recovery_ratio"], .5)

    def test_missing_telemetry_and_zero_denominators(self):
        self.start()
        result = self.record({
            "usage": {"none": evidence(None, provenance="unavailable", reason="sem fonte")},
            "assessment": {"check": evidence({"requirements": {}}, provenance="reported")},
        })
        self.assertIsNone(result["summary"]["agent_usage"]["a"]["value"])
        result = self.record({"usage": {"empty": usage("event", calls=0, input_tokens=0,
                                                     cached_input_tokens=0, output_tokens=0)}})
        self.assertIsNone(result["summary"]["indicators"]["value"]["cache_ratio"])
        self.assertIsNone(result["summary"]["indicators"]["value"]["tokens_per_call"])
        self.assertIsNone(result["summary"]["indicators"]["value"]["completion_ratio"])

    def test_counters_incremental_and_overlap(self):
        baseline = evidence({"agent": "root", "stream": "root-thread",
                             "counters": {"calls": 4, "input_tokens": 20, "cached_input_tokens": 5,
                                          "output_tokens": 10, "reasoning_output_tokens": 2}})
        self.start("--evidence", self.file({"baseline": {"a": baseline}}))
        data = usage("cumulative", calls=6, input_tokens=32, cached_input_tokens=9, output_tokens=16,
                     reasoning_output_tokens=3)
        report = self.record({"usage": {"a": data}})
        totals = report["summary"]["indicators"]["value"]
        self.assertEqual(totals["input_tokens"], 12)
        self.assertEqual(totals["uncached_input_tokens"], 8)
        self.assertEqual(totals["tokens_per_call"], 9)
        self.assertEqual(totals["reasoning_output_tokens"], 1)
        self.cli("finish", "demo", "--session", "a", "--state", "interrupted")
        self.cli("start", "demo", "--session", "b", "--evidence",
                 self.file({"baseline": {"old": baseline}}))
        report = self.record({"usage": {"b": data}}, session="b")
        row = report["summary"]["agent_usage"]["b"]["value"]["root"]
        self.assertIsNone(row["totals"]["input_tokens"])
        self.assertIn("sobreposição", row["samples"][0]["reason"])

    def test_counter_reset(self):
        baseline = evidence({"agent": "root", "stream": "root-thread", "counters": {"calls": 6}})
        self.start("--evidence", self.file({"baseline": {"a": baseline}}))
        result = self.record({"usage": {"a": usage("cumulative", calls=2)}})
        row = result["summary"]["agent_usage"]["a"]["value"]["root"]
        self.assertIsNone(row["totals"]["calls"])
        self.assertIn("reinicialização", row["samples"][0]["reason"])

    def test_duplicate_events_and_multiple_agents(self):
        self.start()
        first = usage("event", input_tokens=30)
        other = evidence(dict(agent="gui", stream="gui-thread", mode="event",
                              counters={"input_tokens": 7}))
        self.record({"usage": {"one": first, "two": other}})
        self.record({"usage": {"one": first}})
        result = self.cli("report", "demo")
        self.assertEqual(result["summary"]["indicators"]["value"]["input_tokens"], 37)
        self.cli("start", "demo", "--session", "b")
        self.record({"usage": {"one": first}}, session="b")
        self.assertEqual(len(self.cli("report", "demo")["report"]["evidence"]["usage"]), 2)
        self.cli("status", "demo", "--session", "b", "--evidence",
                 self.file({"usage": {"one": usage("event", input_tokens=99)}}), code=2)

    def test_git_explicit_commits_preexisting_and_concurrent(self):
        self.git("init", "-q")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "user.name", "Fixture")
        self.git("config", "commit.gpgsign", "false")
        self.git("commit", "--allow-empty", "-qm", "base")
        base = self.git("rev-parse", "HEAD")
        (self.repo / ".gitignore").write_text(".codex/metrics/\n")
        (self.repo / "preexisting").write_text("work\n")
        result = self.start()
        self.assertEqual(result["report"]["git_initial"]["head"], base)
        self.assertIn({"status": "??", "path": "preexisting"}, result["report"]["git_initial"]["changes"])
        (self.repo / "own").write_text("one\ntwo\n")
        self.git("add", "own")
        self.git("commit", "-qm", "own")
        own = self.git("rev-parse", "HEAD")
        self.git("add", "preexisting")
        self.git("commit", "-qm", "concurrent")
        self.cli("finish", "demo", "--session", "a", "--commit", base, code=2)
        final = self.cli("finish", "demo", "--session", "a", "--commit", own)["report"]
        self.assertEqual(final["sessions"]["a"]["commits"]["value"], {
            "commits": [own],
            "files": [{"path": "own", "category": "other", "added": 2, "removed": 0, "binary_changes": 0}],
        })
        self.assertNotEqual(final["git_final"]["head"], own)

    def test_invalid_and_private_data_do_not_write_or_echo(self):
        self.start()
        previous = self.report_file.read_bytes()
        for bad in (
            {"conversation": "private"},
            {"assessment": {"x": evidence({"requirements": {}, "prompt": "private"})}},
            {"problem": {"x": evidence(None)}},
            {"usage": {"x": usage("event", calls=True)}},
            {"usage": {"x": usage("event", input_tokens=1, cached_input_tokens=2)}},
            {"agent": {"x": evidence({"agent": "root"}, source="Bearer fixture-private")}},
            {"agent": {"x": evidence({"agent": "root"}, source="/home/fixture/documento")}},
        ):
            result = self.cli("status", "demo", "--session", "a", "--evidence", self.file(bad), code=2)
            self.assertNotIn("fixture-private", result.stderr)
            self.assertNotIn("/home/", result.stderr)
            self.assertEqual(self.report_file.read_bytes(), previous)
        invalid = Path(self.file({}))
        invalid.write_text('{"usage": {}, "usage": {}}')
        self.cli("status", "demo", "--session", "a", "--evidence", str(invalid), code=2)
        self.cli("start", "../outside", "--session", "a", code=2)

    def test_coverage_and_incomplete_comparison(self):
        self.start()
        revision = "a" * 40
        summary = Path(self.file({}))
        summary.write_text("core 97/100 97.00% mínimo 97% objetivo 99% atingido\n"
                           "infra sem evidência de execução\n")
        value = {"execution": {"revision": revision, "local_state": "clean",
                               "origin": "local", "execution": "reused"}}
        data = self.file({"coverage": {"cov": evidence(value)}})
        report = self.cli("status", "demo", "--session", "a", "--evidence", data,
                          "--coverage-summary", str(summary), "--coverage-id", "cov")
        cov = report["report"]["evidence"]["coverage"]["cov"]["value"]
        self.assertEqual(cov["components"], {"core": {"covered": 97, "found": 100}})
        self.assertEqual(cov["execution"]["revision"], revision)
        self.cli("start", "demo", "--session", "b")
        result = self.cli("compare", "demo/a", "demo/b", "demo/a")
        block = result["groups"][0]
        self.assertEqual(block["sample_size"], 2)
        self.assertEqual(block["statistics"]["value"]["cache_ratio"],
                         {"observed": 0, "missing": 2, "median": None, "min": None, "max": None})

    def test_optional_storage_and_legacy_report(self):
        previous = self.start()["report"]
        self.assertNotIn("storage", previous["evidence"])
        self.assertEqual(self.cli("report", "demo")["report"], previous)
        storage = {
            "filesystem": evidence({"disk_free_before_bytes": 100, "disk_free_after_bytes": 90}, "statvfs"),
            "allocated": evidence({
                "project_size_before_bytes": 30, "project_size_after_bytes": 26,
                "target_size_before_bytes": 20, "target_size_after_bytes": 16,
                "coverage_artifacts_before_bytes": 12, "coverage_artifacts_after_bytes": 8,
            }, "du -x"),
            "cleanup": evidence({"cleanup_reclaimed_bytes": 6}, "du --apparent-size"),
        }
        result = self.record({"storage": storage})
        for ident, observation in storage.items():
            self.assertEqual(result["report"]["evidence"]["storage"][ident], {**observation, "session": "a"})
        self.cli("status", "demo", "--session", "a", "--evidence", self.file({
            "storage": {"invalid": evidence({"cleanup_reclaimed_bytes": -1})},
        }), code=2)
        self.assertEqual(self.cli("report", "demo")["report"], result["report"])

    def exec_capture(self, *rows):
        path = Path(self.tmp.name) / "exec.jsonl"
        path.write_text("".join(json.dumps(row) + "\n" for row in rows))
        return str(path)

    def test_exec_turn_usage_retry_multiple_agents_and_overlap(self):
        self.start()
        terminal = dict(type="turn.completed", usage=dict(
            input_tokens=40, cached_input_tokens=30, output_tokens=10, reasoning_output_tokens=3,
            private="bearer fixture-private"))
        started = dict(type="turn.started")
        rows = (started, dict(type="item.completed", item={"text": "fixture-private"}),
                terminal, terminal, started, terminal)
        path = self.exec_capture(dict(type="thread.started", thread_id="thread-a"), *rows)
        args = ("collect", "demo", "--session", "a", "--source", "exec", "--input", path)
        result = self.cli(*args, "--model", "model-demo", "--effort", "high")
        self.assertEqual(result, self.cli(*args, "--model", "model-demo", "--effort", "high"))
        self.cli(*args, "--agent", "child", code=2)
        self.exec_capture(dict(type="thread.started", thread_id="thread-b"), *rows)
        result = self.cli(*args, "--agent", "child")
        self.assertIsNone(result["summary"]["indicators"]["value"]["calls"])
        self.assertEqual(result["summary"]["indicators"]["value"]["turns"], 4)
        self.assertEqual(result["summary"]["indicators"]["value"]["input_tokens"], 160)
        self.assertNotIn("fixture-private", self.report_file.read_text())

    def test_exec_incomplete_and_out_of_order(self):
        self.start()
        header = dict(type="thread.started", thread_id="thread-a")
        start = dict(type="turn.started")
        complete = dict(type="turn.completed", usage=dict(
            input_tokens=0, cached_input_tokens=0, output_tokens=5))
        path = self.exec_capture(header, complete)
        args = ("collect", "demo", "--session", "a", "--source", "exec", "--input", path)
        self.cli(*args, code=2)
        self.exec_capture(header, start, complete, start, dict(type="turn.completed"))
        result = self.cli(*args)
        telemetry = result["summary"]["telemetry"]
        self.assertEqual(telemetry["completeness"], "partial")
        self.assertEqual(telemetry["observed_counters"]["total_tokens"], 5)
        self.assertIsNone(telemetry["observed_cache_ratio"])
        self.assertIsNone(result["summary"]["indicators"]["value"]["total_tokens"])

    def rollout(self):
        thread = "01234567-0123-4567-8abc-0123456789ab"
        storage = Path(self.tmp.name) / "codex"
        directory = storage / "sessions/2026/12/21"
        directory.mkdir(parents=True)
        path = directory / f"rollout-test-{thread}.jsonl"
        path.touch()
        self.addCleanup(patch.stopall)
        patch.dict(os.environ, {"CODEX_HOME": str(storage), "CODEX_THREAD_ID": thread}).start()

        def append(kind, *, stamp="2026-12-21T12:00:00Z", **payload):
            with path.open("a", encoding="utf-8") as capture:
                capture.write(json.dumps(dict(type=kind, payload=payload, timestamp=stamp)) + "\n")

        append("session_meta", id=thread, cwd=str(self.repo), cli_version="0.179.0")
        return path, append

    def test_rollout_delta_configuration_and_redaction(self):
        self.start()
        _, append = self.rollout()

        def observe(tokens, output, used):
            append("event_msg", stamp=f"2026-12-21T12:00:{used:02d}Z", type="token_count", info={
                "total_token_usage": dict(input_tokens=tokens, cached_input_tokens=tokens // 2,
                                          output_tokens=output, reasoning_output_tokens=output // 2,
                                          total_tokens=tokens + output),
                "model_context_window": 32000,
            }, rate_limits={"limit_id": "codex", "primary": {"window_minutes": 300,
                            "used_percent": used, "resets_at": 1797886800}})
        observe(10, 4, 20)
        before = ("collect", "demo", "--session", "a", "--phase", "before")
        after = ("collect", "demo", "--session", "a", "--phase", "after")
        self.cli(*before)
        append("turn_context", model="model-a", effort="low", cwd=str(self.repo))
        append("event_msg", stamp="2026-12-21T12:00:20Z", type="task_started", turn_id="t1")
        append("response_item", type="message", content="password=fixture-private")
        observe(20, 8, 21)
        observe(20, 8, 21)
        append("event_msg", stamp="2026-12-21T12:00:21Z", type="task_complete", turn_id="t1")
        append("event_msg", stamp="2026-12-21T12:00:21Z", type="task_complete", turn_id="t1")
        append("turn_context", model="model-b", effort="high")
        append("event_msg", stamp="2026-12-21T12:00:21Z", type="task_started", turn_id="t2")
        observe(30, 12, 22)
        append("compacted", message="fixture-private")
        append("event_msg", stamp="2026-12-21T12:00:22Z", type="task_complete", turn_id="t2")
        result = self.cli(*after)
        self.assertEqual(self.cli(*after), result)
        agent = result["summary"]["agent_usage"]["a"]["value"]["root"]
        self.assertEqual(agent["model"], "model-a, model-b")
        self.assertEqual(agent["effort"], "high, low")
        self.assertEqual(agent["totals"]["turns"], 2)
        self.assertEqual(agent["totals"]["compactions"], 1)
        self.assertEqual(agent["totals"]["total_tokens"], 28)
        self.assertEqual(agent["totals"]["uncached_input_tokens"], 10)
        self.assertEqual(agent["totals"]["reasoning_output_tokens"], 4)
        self.assertIsNone(agent["totals"]["calls"])
        self.assertEqual(result["summary"]["quota"]["five_hour"]["observed_pp"], 2)
        self.assertNotIn("fixture-private", self.report_file.read_text())

    def test_rollout_incomplete_and_rewritten_prefix(self):
        self.start()
        path, append = self.rollout()
        after = ("collect", "demo", "--session", "a", "--phase", "after")
        self.cli(*after, code=2)
        append("turn_context", model="first", effort="low")
        self.cli("collect", "demo", "--session", "a", "--phase", "before")
        state = self.report_file.read_bytes()
        path.write_text(path.read_text().replace("first", "other"))
        self.assertIn("prefixo", self.cli(*after, code=2).stderr)
        self.assertEqual(self.report_file.read_bytes(), state)
        path.unlink()
        self.cli(*after, code=2)

    def test_rollout_resume_reset_and_events_out_of_order(self):
        self.start()
        _, append = self.rollout()

        def observe(n, stamp):
            append("event_msg", stamp=stamp, type="token_count", info={"total_token_usage": {
                "input_tokens": n, "cached_input_tokens": n, "output_tokens": n,
                "reasoning_output_tokens": n, "total_tokens": n * 2,
            }})
        t1, t2, t3, t4 = (f"2026-12-21T12:00:0{n}Z" for n in range(1, 5))
        observe(10, t1)
        self.cli("collect", "demo", "--session", "a", "--phase", "before")
        observe(15, t2)
        self.cli("collect", "demo", "--session", "a", "--phase", "after")
        self.cli("finish", "demo", "--session", "a", "--state", "interrupted")
        self.cli("start", "demo", "--session", "b")
        self.cli("collect", "demo", "--session", "b", "--phase", "before")
        observe(4, t4)
        observe(20, t3)
        result = self.cli("collect", "demo", "--session", "b", "--phase", "after")
        session = result["summary"]["telemetry"]
        self.assertIn("counter_reset", session["issues"])
        self.assertIn("events_out_of_order", session["issues"])
        self.assertIsNone(session["observed_counters"]["input_tokens"])
        task = self.cli("report", "demo")["summary"]
        self.assertIsNone(task["telemetry"]["observed_counters"]["input_tokens"])
        first = self.cli("report", "demo", "--session", "a")["summary"]
        self.assertEqual(first["telemetry"]["observed_counters"]["input_tokens"], 5)

    def test_opt_in_capture_unavailable_and_compact_summary(self):
        with patch.dict(os.environ, {"CODEX_THREAD_ID": ""}):
            self.start("--capture-rollout")
            self.cli("finish", "demo", "--session", "a", "--capture-rollout")
        result = self.cli("report", "demo", "--format", "summary", raw=True)
        self.assertIn("Consumo da execução", result.stdout)
        self.assertIn("indisponível", result.stdout)
        self.assertNotIn("git_initial", result.stdout)

    def test_quota_comparison_counts_renewal_and_concurrency(self):
        self.start()
        common = ("quota", "demo", "--session", "a", "--weekly", "75",
                  "--weekly-reset-at", "2026-12-21T13:00:00Z")
        self.cli(*common, "--phase", "before", "--observed-at", "2026-12-21T12:00:00Z")
        self.cli(*common, "--phase", "after", "--observed-at", "2026-12-21T14:00:00Z",
                 "--concurrent-sessions")
        group, = self.cli("compare", "demo/a")["groups"]
        self.assertEqual(group["quota_quality"]["weekly"]["issues"], {"reset_detected": 1})
        self.assertEqual(group["quota_quality"]["weekly"]["flags"]["concurrent_sessions"], 1)
        self.assertEqual(group["statistics"]["value"]["weekly_account_observed_pp"]["missing"], 1)

    def test_manual_quota_after_finish_and_retry(self):
        self.start()
        before = ("quota", "demo", "--session", "a", "--phase", "before",
                  "--five-hour", "100", "--weekly", "78", "--model", "model-test",
                  "--observed-at", "2026-12-21T12:00:00Z")
        self.cli(*before)
        self.cli("finish", "demo", "--session", "a")
        after = ("quota", "demo", "--session", "a", "--phase", "after",
                 "--five-hour", "83.5", "--weekly", "75", "--concurrent-sessions",
                 "--observed-at", "2026-12-21T13:00:00Z")
        result = self.cli(*after)
        self.assertEqual(result, self.cli(*after))
        summary = result["summary"]["quota"]
        self.assertEqual(summary["five_hour"]["observed_pp"], 16.5)
        self.assertEqual(summary["weekly"]["observed_pp"], 3)
        self.assertIn("concurrent_sessions", summary["weekly"]["flags"])
        invalid = ("quota", "demo", "--session", "a", "--phase", "after")
        for value in ("nan", "-1", "101"):
            self.cli(*invalid, "--weekly", value, code=2)
        self.assertEqual(result["report"], self.cli("report", "demo")["report"])

    def test_manual_quota_reset_order_and_missing_window(self):
        self.start()
        self.cli("quota", "demo", "--session", "a", "--phase", "before",
                 "--five-hour", "75", "--five-hour-reset-at", "2026-12-21T13:00:00Z",
                 "--observed-at", "2026-12-21T12:00:00Z")
        result = self.cli("quota", "demo", "--session", "a", "--phase", "after",
                          "--five-hour", "70", "--observed-at", "2026-12-21T14:00:00Z")
        summary = result["summary"]["quota"]
        self.assertEqual(summary["five_hour"]["issue"], "reset_detected")
        self.assertIsNone(summary["five_hour"]["observed_pp"])
        self.assertEqual(summary["weekly"]["issue"], "incomplete")

    def test_feedback_is_separate_and_after_finish(self):
        self.start()
        self.record({"assessment": {"auto": evidence({
            "requirements": {"r1": {"state": "completed", "reworked": False}},
        }, provenance="reported")}})
        data = self.file({"first_attempt": False, "later_fixes": True, "usability": 4, "regressions": 0})
        self.cli("feedback", "demo", "--id", "bruno", "--evidence", data, code=2)
        self.cli("finish", "demo", "--session", "a")
        result = self.cli("feedback", "demo", "--id", "bruno", "--evidence", data)
        self.assertEqual(result["report"]["feedback"]["bruno"]["source"], "avaliação humana")
        self.assertIn("auto", result["report"]["evidence"]["assessment"])
        self.assertEqual(result["summary"]["indicators"]["value"]["first_success_ratio"], 0)
        self.assertEqual(result["summary"]["indicators"]["value"]["completion_ratio"], 1)

    def test_concurrent_writers_and_interrupted_replace(self):
        self.start()

        def record(index):
            return self.record({"problem": {f"p{index}": evidence(
                {"category": "TOOL", "symptom": f"fixture {index}", "origin": "external",
                 "state": "resolved"}, provenance="reported")}})

        with concurrent.futures.ThreadPoolExecutor(max_workers=5) as pool:
            results = [pool.submit(record, index) for index in range(12)]
            while not all(result.done() for result in results):
                self.assertEqual(json.loads(self.report_file.read_bytes())["task"], "demo")
            for result in results:
                result.result()
        self.assertEqual(len(self.cli("report", "demo")["report"]["evidence"]["problem"]), 12)
        previous = self.report_file.read_bytes()
        spec = importlib.util.spec_from_file_location("metrics", SCRIPT)
        collector = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(collector)
        with patch.object(collector.os, "replace", side_effect=OSError):
            with self.assertRaises(OSError):
                collector.atomic_json(self.report_file, {"incomplete": True})
        self.assertEqual(self.report_file.read_bytes(), previous)
        self.assertFalse(list(self.directory.glob(".pending-*")))


if __name__ == "__main__":
    unittest.main()
