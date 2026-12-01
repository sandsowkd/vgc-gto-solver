#!/usr/bin/env python3
"""Compare coverage publication using frozen native and loopback SSE inputs."""

import argparse
import hashlib
import http.client
import json
import os
import socket
import subprocess
import time
from contextlib import contextmanager
from pathlib import Path
from tempfile import TemporaryDirectory

from gengar_snow_staged import materialize
from evaluate_strategy import binary_digest, save_report  # noqa: E402
from native_default_budget import CONTROL_CASES
from native_staged import timing_summary
from shared_default_gate import ARCHIVE, COLLECTION, MANIFEST, load

FROZEN = ARCHIVE / "shared-default-native.json.gz"
REQUEST = ARCHIVE.parent / "sampling-window" / "weighted-rain-sand-request.json"
REQUEST_SHA = "13d4d8d5dbe61c6a91f56dd8d6c366e95612e1a72e909d0e82358f21e5f88003"
BASELINE = "8b6aa0a6d6faf03bbe85ef6f98e53f29898988c6"


def canonical(value):
    if isinstance(value, dict):
        return {k: canonical(v) for k, v in value.items() if k not in ("runtime", "native_ns")}
    if isinstance(value, list):
        return [canonical(v) for v in value]
    return value


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def native_call(binary, fixture, seed, controls=False):
    args = [str(binary), str(fixture), "--seed", str(seed)]
    if controls:
        args.append("--controls")
    return json.loads(subprocess.check_output(args, timeout=10))


def time_case(binaries, fixture, case, candidate_first):
    timings = []
    for first in (candidate_first, not candidate_first):
        order = ("candidate", "baseline") if first else ("baseline", "candidate")
        pair = {a: native_call(binaries[a], fixture, case["seed"]) for a in order}
        base, candidate = pair["baseline"], pair["candidate"]
        assert canonical(base) == canonical(candidate)
        result = base["result"]
        assert result["matrix"]["requested_samples_complete"] and result["matrix"]["samples"] == 256
        assert result["matrix"]["truncations"] == result["coverage"]["censored_rollouts"] == 0
        assert len(base["checkpoints"]) == 1 and base["checkpoints"][0]["samples"] == 2
        assert base["checkpoints"][0]["covered"] == base["progress"]["covered"] == 2
        assert base["progress"]["samples"] == 256 and base["progress"]["censored_rollouts"] == 0
        # The archive has a fixed arm for the same position, seed and alternating fit.
        chooser = 1 if len(result["actions"][0]) == 2 else 2
        assert case["timings"][0]["fixed"]["interactive_strategy"] == result["solution"][f"player{chooser}"]
        timings.append({"staged_first": first, "fixed": {"native_ns": base["native_ns"]},
                        "staged": {"native_ns": candidate["native_ns"]},
                        "result_sha256": digest(canonical(base)), "samples": 256, "censored": 0})
    assert timings[0]["result_sha256"] == timings[1]["result_sha256"]
    return timings


def check_controls(binaries, fixture, seed):
    raw = {a: native_call(b, fixture, seed, controls=True) for a, b in binaries.items()}
    assert canonical(raw["baseline"]) == canonical(raw["candidate"])
    by_name = {r["scenario"]: r for r in raw["baseline"]}
    capped = by_name["one_turn_cap"]["run"]
    assert capped["result"]["matrix"]["samples"] == capped["progress"]["censored_rollouts"] == 256
    assert capped["result"]["matrix"]["truncations"] == 256 and capped["result"]["solution"] is None
    assert by_name["expired_at_start"]["result"]["matrix"]["samples"] == 0
    assert by_name["expired_at_start"]["result"]["solution"] is None
    partial = by_name["deadline_after_checkpoint"]
    assert partial["checkpoint"]["samples"] == partial["progress"]["samples"] == 2
    assert not partial["result"]["matrix"]["requested_samples_complete"]
    cancelled = by_name["cancel_after_checkpoint"]
    assert cancelled["error"] == "Solve cancelled" and cancelled["progress"]["samples"] == 2
    return raw


def native(binaries, trick_positions, output):
    frozen, source_hash = load(FROZEN)
    assert frozen["status"] == "complete"
    assert sum(len(s["fixtures"]) for s in frozen["suites"]) == 97
    report = {"status": "in_progress", "baseline_revision": BASELINE, "suite_sha256": source_hash,
              "binary_sha256": {a: binary_digest(b) for a, b in binaries.items()},
              "suites": [], "controls": []}
    save_report(output, report)
    index = 0
    with TemporaryDirectory() as temp:
        directory = Path(temp)
        _, snow = materialize(directory)
        _, rain = materialize(directory, collection=COLLECTION, manifest_path=MANIFEST, opening="rain-sand")
        for s in frozen["suites"]:
            title = s["suite"]
            suite = {"suite": title, "fixtures": []}
            report["suites"].append(suite)
            for row in s["fixtures"]:
                name, sha = row["fixture"], row["fixture_sha256"]
                if title == "trick-room-rain":
                    fixture = (trick_positions / name).resolve()
                else:
                    fixture = (snow if title == "gengar-snow" else rain)[name][0]
                assert hashlib.sha256(fixture.read_bytes()).hexdigest() == sha
                cases = []
                for case in row["seeds"]:
                    cases.append({"seed": case["seed"], "timings": time_case(binaries, fixture, case, bool(index % 2))})
                    index += 1
                suite["fixtures"].append({"fixture": name, "fixture_sha256": sha, "seeds": cases})
                if name in CONTROL_CASES:
                    seed = CONTROL_CASES[name]
                    report["controls"].append({"fixture": name, "seed": seed,
                                               "results": check_controls(binaries, fixture, seed)})
                save_report(output, report)
                print(f"{title} {len(suite['fixtures'])}/{len(s['fixtures'])} {name}", flush=True)
            summary = timing_summary(suite)
            suite["timing_summary"] = {
                "baseline_native_ns": summary["fixed_native_ns"], "candidate_native_ns": summary["staged_native_ns"],
                "saved_fraction": summary["saved_fraction"], "descriptive_interval_95": summary["descriptive_interval_95"],
                "collection_seed_groups": summary["collection_seed_groups"],
                "native_ns_by_order": {k: {"baseline": v["fixed"], "candidate": v["staged"]}
                                       for k, v in zip(("baseline_first", "candidate_first"),
                                                       summary["native_ns_by_order"].values(), strict=True)},
            }
    assert index == 291 and len(report["controls"]) == 2
    assert {a: binary_digest(b) for a, b in binaries.items()} == report["binary_sha256"]
    report["status"] = "complete"
    save_report(output, report)


@contextmanager
def server(binary, threads=1):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    env = {**os.environ, "VGC_BIND": f"127.0.0.1:{port}", "VGC_THREADS": str(threads)}
    process = subprocess.Popen([str(binary)], env=env, stdout=subprocess.DEVNULL)
    try:
        for _ in range(100):
            client = http.client.HTTPConnection("127.0.0.1", port, timeout=1)
            try:
                client.request("GET", "/api/health")
                health = client.getresponse()
                if health.status == 200 and json.loads(health.read())["ok"]:
                    break
            except (OSError, http.client.HTTPException):
                pass
            finally:
                client.close()
            if process.poll() is not None:
                raise RuntimeError(f"Local server exited before reporting healthy: {binary}")
            time.sleep(0.1)
        else:
            raise TimeoutError(f"Local server did not report healthy: {binary}")
        yield port
    finally:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


def stream(port, body, expected_threads=None, *, expected_groups=6, record_result_hash=False):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=40)
    started = time.perf_counter()
    events = []
    final = None
    try:
        client.request("POST", "/api/solve-stream", body=body, headers={"Content-Type": "application/json"})
        response = client.getresponse()
        if response.status != 200:
            raise RuntimeError(f"Streaming API returned {response.status}: {response.read().decode()}")
        assert response.getheader("Content-Type") == "text/event-stream"
        for line in response:
            if not line.startswith(b"data: "):
                continue
            elapsed_ms = (time.perf_counter() - started) * 1000
            event = json.loads(line[6:])
            if "error" in event:
                raise RuntimeError(event["error"])
            if "progress" in event:
                events.append({"ms": elapsed_ms, "progress": event["progress"]})
            if "checkpoint" in event:
                c = event["checkpoint"]
                events.append({"ms": elapsed_ms, "coverage": c["coverage"],
                               "checkpoint_sha256": digest(c), "strategy_value": c["provisional"]["solution"]["value"]})
            if "result" in event:
                r = event["result"]
                assert final is None
                if expected_threads is not None:
                    assert r["config"]["sampling"]["threads"] == expected_threads
                final = {"ms": elapsed_ms, "runtime": r["runtime"], "coverage": r["coverage"],
                         "censored_matrix_rollouts": r["matrix"]["truncations"], "warnings": r["warnings"],
                         "kind": "full" if r["solution"] else "provisional" if r.get("provisional") else "diagnostics",
                         "strategy_sha256": digest({"solution": r["solution"], "provisional": r.get("provisional")})}
                if record_result_hash:
                    final["result_sha256"] = digest(canonical(r))
    finally:
        client.close()
    assert final is not None and len(final["coverage"]["groups"]) == expected_groups
    return {"events": events, "final": final}


def weighted(binaries, output):
    raw = REQUEST.read_bytes()
    assert hashlib.sha256(raw).hexdigest() == REQUEST_SHA
    payload = json.loads(raw)
    assert payload["anytime"] and payload["config"]["budget_ms"] == 30_000
    assert payload["config"]["sampling"]["seed"] == 1 and payload["config"]["sampling"]["samples_per_cell"] == 1
    payload["config"]["sampling"]["threads"] = 1
    body = json.dumps(payload, separators=(",", ":")).encode()
    report = {"status": "in_progress", "baseline_revision": BASELINE, "source_request_sha256": REQUEST_SHA,
              "effective_request_sha256": hashlib.sha256(body).hexdigest(), "config": payload["config"],
              "binary_sha256": {a: binary_digest(b) for a, b in binaries.items()}, "pairs": []}
    save_report(output, report)
    with server(binaries["baseline"]) as baseline_port, server(binaries["candidate"]) as candidate_port:
        ports = {"baseline": baseline_port, "candidate": candidate_port}
        for number in range(4):
            order = ("baseline", "candidate") if number % 2 == 0 else ("candidate", "baseline")
            pair = {"order": order}
            for a in order:
                pair[a] = stream(ports[a], body)
                f = pair[a]["final"]
                print(f"pair {number + 1} {a} {f['coverage']['sampled_pairs']} pairs at {f['ms']:.0f} ms", flush=True)
            report["pairs"].append(pair)
            save_report(output, report)
    assert {a: binary_digest(b) for a, b in binaries.items()} == report["binary_sha256"]
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("native", "weighted"))
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--trick-positions", type=Path)
    args = parser.parse_args()
    binaries = {"baseline": args.baseline.resolve(), "candidate": args.candidate.resolve()}
    args.output.touch(exist_ok=False)
    if args.mode == "native":
        if args.trick_positions is None:
            parser.error("native requires --trick-positions")
        native(binaries, args.trick_positions, args.output)
    else:
        weighted(binaries, args.output)
