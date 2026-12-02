#!/usr/bin/env python3
"""Compare two builds on frozen anytime solver requests."""

import argparse
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path

from coverage_publication import REQUEST, REQUEST_SHA, server, stream
from evaluate_strategy import binary_digest, save_report  # noqa: E402
from weighted_thread_count import verify_server_limit


BASELINE = "f804d5fcccd344331de8f57814d52bf3db2d65d3"
CPU = Path("/sys/fs/cgroup")
CONTROL_PATH = REQUEST.parent.parent / "solve-stream-parser"
CONTROLS = {
    "gengar-snow": "a4d796aef41f5bd5f484e931ae773abdfebf1fc82fd07ad1c216e117b6d5a74c",
    "complete": "db88dd1d2a3721c5fb0684a68e656accc6fcf35583433b75a7ffcb7187082729",
}


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def read_fixture(path, digest):
    raw = path.read_bytes()
    assert sha256(raw) == digest
    return json.loads(raw)


def request_body(payload, threads, budget):
    payload["anytime"] = True
    payload["config"]["sampling"]["threads"] = threads
    payload["config"]["budget_ms"] = budget
    return json.dumps(payload, separators=(",", ":")).encode()


def cpu_stat():
    return {name: int(value) for name, value in
            (line.split() for line in (CPU / "cpu.stat").read_text().splitlines())}


def arm(port, body, threads, groups, fixed_work):
    start = cpu_stat()
    result = stream(port, body, expected_threads=threads, expected_groups=groups,
                    record_result_hash=fixed_work)
    stop = cpu_stat()
    result["cpu_stat_delta"] = {key: stop[key] - start[key] for key in start}
    return result


def checkpoints(result):
    return {e["coverage"]["sampled_pairs"]: e["checkpoint_sha256"]
            for e in result["events"] if "checkpoint_sha256" in e}


def compare(pair):
    baseline = checkpoints(pair["arms"]["baseline"])
    candidate = checkpoints(pair["arms"]["candidate"])
    shared = sorted(baseline.keys() & candidate.keys())
    pair["matching_checkpoints"] = [n for n in shared if baseline[n] == candidate[n]]
    pair["mismatched_checkpoints"] = [n for n in shared if baseline[n] != candidate[n]]


def run(binaries, output, *, baseline_revision=BASELINE):
    weighted = read_fixture(REQUEST, REQUEST_SHA)
    bodies = {workers: request_body(weighted, workers, 30_000) for workers in (1, 2)}
    control_bodies = {name: request_body(read_fixture(CONTROL_PATH / f"{name}-request.json", digest),
                                        2, 60_000) for name, digest in CONTROLS.items()}
    report = {
        "status": "in_progress", "baseline_revision": baseline_revision,
        "source_request_sha256": REQUEST_SHA, "control_source_sha256": CONTROLS,
        "request_sha256": {workers: sha256(body) for workers, body in bodies.items()},
        "control_request_sha256": {name: sha256(body) for name, body in control_bodies.items()},
        "binary_sha256": {name: binary_digest(binary) for name, binary in binaries.items()},
        "cpu_max": (CPU / "cpu.max").read_text().strip(),
        "cpu_affinity": sorted(os.sched_getaffinity(0)), "pairs": [], "controls": [],
    }
    save_report(output, report)
    with ExitStack() as stack:
        ports = {name: stack.enter_context(server(binary, threads=2)) for name, binary in binaries.items()}
        assert {verify_server_limit(port) for port in ports.values()} == {2}
        for index in range(4):
            for workers, body in bodies.items():
                order = ("baseline", "candidate") if (index + workers) % 2 else ("candidate", "baseline")
                pair = {"workers": workers, "order": order, "arms": {}}
                report["pairs"].append(pair)
                for name in order:
                    pair["arms"][name] = arm(ports[name], body, workers, groups=6, fixed_work=False)
                    final = pair["arms"][name]["final"]
                    coverage = final["coverage"]
                    assert coverage["total_pairs"] == 126_024
                    print(f"pair {index + 1}, {workers} workers: {name} {final['kind']} "
                          f"{coverage['sampled_pairs']} pairs at {final['ms']:.0f} ms", flush=True)
                    save_report(output, report)
                compare(pair)
                save_report(output, report)

        for index, (name, body) in enumerate(control_bodies.items()):
            order = ("baseline", "candidate") if index % 2 == 0 else ("candidate", "baseline")
            pair = {"fixture": name, "workers": 2, "order": order, "arms": {}}
            report["controls"].append(pair)
            for which in order:
                pair["arms"][which] = arm(ports[which], body, 2, groups=1, fixed_work=True)
                print(f"control {name}: {which} {pair['arms'][which]['final']['kind']}", flush=True)
                save_report(output, report)
            compare(pair)
            results = [a["final"] for a in pair["arms"].values()]
            pair["full_result_matches"] = (all(r["kind"] == "full" for r in results)
                                           and results[0]["result_sha256"] == results[1]["result_sha256"])
            save_report(output, report)
    assert {name: binary_digest(binary) for name, binary in binaries.items()} == report["binary_sha256"]
    report["status"] = "complete"
    save_report(output, report)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--baseline-revision", default=BASELINE)
    args = parser.parse_args()
    args.output.touch(exist_ok=False)
    run({"baseline": args.baseline.resolve(), "candidate": args.candidate.resolve()}, args.output,
        baseline_revision=args.baseline_revision)
