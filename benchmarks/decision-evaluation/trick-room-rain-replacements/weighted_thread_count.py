#!/usr/bin/env python3
"""Measure one versus two workers on the frozen six-lineup solve."""

import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path

from coverage_publication import BASELINE, REQUEST, REQUEST_SHA, server, stream
from evaluate_strategy import binary_digest, save_report  # noqa: E402


def verify_server_limit(port):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=3)
    try:
        client.request("GET", "/api/catalog")
        response = client.getresponse()
        assert response.status == 200
        return json.loads(response.read())["limits"]["max_threads"]
    finally:
        client.close()


def run(binary, output):
    raw = REQUEST.read_bytes()
    assert hashlib.sha256(raw).hexdigest() == REQUEST_SHA
    payload = json.loads(raw)
    assert payload["anytime"] and payload["config"]["budget_ms"] == 30_000
    assert payload["config"]["sampling"]["seed"] == 1 and payload["config"]["sampling"]["samples_per_cell"] == 1
    bodies = {}
    for threads in (1, 2):
        payload["config"]["sampling"]["threads"] = threads
        bodies[threads] = json.dumps(payload, separators=(",", ":")).encode()
    report = {
        "status": "in_progress", "baseline_revision": BASELINE, "binary_sha256": binary_digest(binary),
        "source_request_sha256": REQUEST_SHA,
        "request_sha256": {t: hashlib.sha256(body).hexdigest() for t, body in bodies.items()},
        "cpu_max": Path("/sys/fs/cgroup/cpu.max").read_text().strip(),
        "cpu_affinity": sorted(os.sched_getaffinity(0)), "pairs": [],
    }
    save_report(output, report)
    with server(binary, threads=2) as port:
        report["server_limit"] = verify_server_limit(port)
        assert report["server_limit"] == 2
        for index in range(4):
            order = (1, 2) if index % 2 == 0 else (2, 1)
            pair = {"order": order, "arms": {}}
            for t in order:
                pair["arms"][t] = stream(port, bodies[t], expected_threads=t)
                f = pair["arms"][t]["final"]
                print(f"pair {index + 1} {t} workers {f['coverage']['sampled_pairs']} pairs at {f['ms']:.0f} ms", flush=True)
            report["pairs"].append(pair)
            save_report(output, report)
    assert binary_digest(binary) == report["binary_sha256"]
    report["status"] = "complete"
    save_report(output, report)


def confirm_automatic(binary):
    raw = REQUEST.read_bytes()
    assert hashlib.sha256(raw).hexdigest() == REQUEST_SHA
    payload = json.loads(raw)
    assert payload["config"]["sampling"]["threads"] == 0
    body = json.dumps(payload, separators=(",", ":")).encode()
    with server(binary, threads=2) as port:
        assert verify_server_limit(port) == 2
        result = stream(port, body, expected_threads=2)
    return {"request_sha256": hashlib.sha256(body).hexdigest(), "effective_threads": 2, **result}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--confirm-automatic", action="store_true")
    args = parser.parse_args()
    args.output.touch(exist_ok=False)
    run(args.binary.resolve(), args.output)
    if args.confirm_automatic:
        report = json.loads(args.output.read_text())
        report["automatic_confirmation"] = confirm_automatic(args.binary.resolve())
        save_report(args.output, report)
