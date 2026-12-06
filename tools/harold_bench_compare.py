#!/usr/bin/env python3
"""Compare a Harold benchmark run with a recorded baseline.

CPU time is the comparison metric: it is the work the renderer did, independent of what else competed for the cores.
Image hashes must match; a hash change means the run rendered a different picture and needs an explicit decision.

    tools/harold_bench_compare.py docs/harold-bench-baseline.json /tmp/run.json
    tools/harold_bench_compare.py baseline.json run.json --cpu 3 --allow-machine-change
"""
import argparse
import json
import sys


def load(path):
    try:
        with open(path, encoding="utf-8") as f:
            doc = json.load(f)
    except (OSError, json.JSONDecodeError) as e:
        sys.exit(f"harold_bench_compare: {path}: {e}")
    if doc.get("format") != 1:
        sys.exit(f"harold_bench_compare: {path}: unsupported format {doc.get('format')}")
    return doc


def same_machine(a, b):
    for key in ("cpu", "logical_cpus", "os", "arch"):
        if a.get(key) != b.get(key):
            return False
    return True


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("baseline")
    ap.add_argument("current")
    ap.add_argument("--cpu", type=float, default=10.0,
                    help="largest allowed CPU regression, percent (default 10; use 3 for interleaved runs on a quiet machine)")
    ap.add_argument("--allow-machine-change", action="store_true",
                    help="compare even when the CPU, core count or OS differ from the baseline")
    args = ap.parse_args()

    base = load(args.baseline)
    cur = load(args.current)
    failed = False

    if not same_machine(base.get("machine", {}), cur.get("machine", {})):
        message = (f"machine differs from the baseline: {base.get('machine')} vs {cur.get('machine')}")
        if args.allow_machine_change:
            print(f"note: {message}; comparing for information only")
        else:
            print(f"FAIL: {message}; record a baseline on this machine or pass --allow-machine-change")
            failed = True

    if base.get("settings") != cur.get("settings"):
        print(f"FAIL: settings differ: {base.get('settings')} vs {cur.get('settings')}")
        failed = True

    base_scenes = {s["name"]: s for s in base.get("scenes", [])}
    cur_scenes = {s["name"]: s for s in cur.get("scenes", [])}
    for name in base_scenes:
        if name not in cur_scenes:
            print(f"FAIL: {name}: missing from the current run")
            failed = True
    for name in cur_scenes:
        if name not in base_scenes:
            print(f"new:  {name}: not in the baseline")

    print(f"{'scene':20} {'baseline cpu':>12} {'current cpu':>12} {'change':>8}  hash")
    for name, old in base_scenes.items():
        new = cur_scenes.get(name)
        if new is None:
            continue
        old_cpu = old.get("cpu_ms_min", old["cpu_ms"])
        new_cpu = new.get("cpu_ms_min", new["cpu_ms"])
        cpu_change = (new_cpu - old_cpu) / max(old_cpu, 1e-9) * 100.0
        wall_change = (new.get("wall_ms_min", new["wall_ms"]) - old.get("wall_ms_min", old["wall_ms"])) / max(old.get("wall_ms_min", old["wall_ms"]), 1e-9) * 100.0
        hash_ok = new["hash"] == old["hash"]
        hash_note = "same" if hash_ok else f"CHANGED {old['hash']} -> {new['hash']}"
        print(f"{name:20} {old_cpu:9.0f} ms {new_cpu:9.0f} ms {cpu_change:+7.1f}%  {hash_note} (wall {wall_change:+.1f}%)")
        if not hash_ok:
            failed = True
        if cpu_change > args.cpu:
            print(f"FAIL: {name}: CPU regressed {cpu_change:.1f}%, over the {args.cpu:.1f}% limit")
            failed = True

    print("FAIL" if failed else "PASS")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
