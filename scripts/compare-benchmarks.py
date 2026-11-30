#!/usr/bin/env python3
"""Merge and compare Oxide benchmark records (DocOps docs/BENCHMARK.md).

Reads record files or folders of them, drops invalid, aborted and unknown-schema
records (unless --include-invalid), removes duplicate run IDs, and prints one row
per comparability key and hardware key: the median of the runs' average FPS,
1% low and p99 frame time, and the spread between runs. --merge writes the
accepted records into one JSON set that this script also reads back.
"""
import argparse
import json
from pathlib import Path
import statistics
import sys

SCHEMA = "oxide-benchmark"
SET_SCHEMA = "oxide-benchmark-set"
SUPPORTED = {1}


def records(paths):
    for path in paths:
        files = sorted(path.glob("*.json")) if path.is_dir() else [path]
        for file in files:
            try:
                data = json.loads(file.read_text(encoding="utf-8"))
            except (OSError, ValueError) as error:
                print(f"skip {file}: {error}", file=sys.stderr)
                continue
            if data.get("schema") == SET_SCHEMA:
                yield from ((file, r) for r in data.get("records", []))
            else:
                yield file, data


def accepted(file, record, include_invalid):
    if record.get("schema") != SCHEMA or record.get("schema_version") not in SUPPORTED:
        return f"unsupported schema {record.get('schema')!r} v{record.get('schema_version')!r}"
    status = record.get("validity", {}).get("status")
    if status != "valid" and not include_invalid:
        codes = ", ".join(e.get("code", "?") for e in record["validity"].get("errors", []))
        return f"{status} ({codes})"
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("paths", nargs="+", type=Path, help="record files, sets or folders")
    parser.add_argument("--include-invalid", action="store_true")
    parser.add_argument("--merge", type=Path, help="write the accepted records as one set")
    args = parser.parse_args()

    kept, seen = [], set()
    for file, record in records(args.paths):
        reason = accepted(file, record, args.include_invalid)
        if reason:
            print(f"skip {file}: {reason}", file=sys.stderr)
        elif record["run_id"] in seen:
            print(f"skip {file}: duplicate run {record['run_id']}", file=sys.stderr)
        else:
            seen.add(record["run_id"])
            kept.append(record)
    if not kept:
        print("No records accepted.", file=sys.stderr)
        return 1

    groups = {}
    for record in kept:
        key = (record["benchmark"]["comparability_key"], record["benchmark"]["hardware_key"])
        groups.setdefault(key, []).append(record)
    print(f"{'runs':>4}  {'avg fps':>9}  {'1% low':>8}  {'p99 ms':>7}  {'run cv':>6}  key / hardware")
    for (key, hardware), group in sorted(groups.items()):
        overall = [r["results"]["overall"] for r in group]
        fps = [o["avg_fps"] for o in overall]
        cv = statistics.stdev(fps) / statistics.mean(fps) if len(fps) > 1 else 0.0
        print(f"{len(group):>4}  {statistics.median(fps):>9.1f}  "
              f"{statistics.median(o['low_1_fps'] for o in overall):>8.1f}  "
              f"{statistics.median(o['frame_time_ms']['p99'] for o in overall):>7.3f}  "
              f"{cv * 100:>5.1f}%  {key} / {hardware}")

    if args.merge:
        args.merge.parent.mkdir(parents=True, exist_ok=True)
        kept.sort(key=lambda r: r["timestamp"]["started_unix_ms"])
        args.merge.write_text(json.dumps({"schema": SET_SCHEMA, "schema_version": 1,
                                          "records": kept}, indent=1) + "\n", encoding="utf-8")
        print(f"Merged {len(kept)} records into {args.merge}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
