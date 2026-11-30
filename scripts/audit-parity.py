#!/usr/bin/env python3
"""Audit registry identity, metadata, recipe and status coverage without claiming gameplay parity."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def audit(root=ROOT):
    raw = (root / "data/beta-reference.json").read_bytes()
    reference = json.loads(raw)
    catalog = json.loads((root / "data/beta-compatibility.json").read_text())
    errors = []
    def check(condition, message):
        if not condition:
            errors.append(message)
    check(catalog["reference_sha256"] == hashlib.sha256(raw).hexdigest(), "Reference digest mismatch; regenerate compatibility catalog")
    for category, count in (("blocks", 97), ("items", 202), ("recipes", 151), ("smelting", 10), ("entities", 56)):
        check(len(catalog[category]) == count, f"{category}: expected {count} entries")
        if category in ("blocks", "items"):
            want = {v["id"] for v in reference[category]} | ({0} if category == "blocks" else set())
            got = [v["id"] for v in catalog[category]]
            check(set(got) == want and len(got) == len(want), f"{category}: missing, duplicate or invented IDs")
        elif category in ("recipes", "smelting"):
            actual = [{k: v for k, v in entry.items() if k in reference[category][i]} for i, entry in enumerate(catalog[category][:len(reference[category])])]
            check(actual == reference[category], f"{category}: definitions diverge from original Java")
    for block in catalog["blocks"]:
        check([v["value"] for v in block["metadata"]] == list(range(16)), f"Block {block['id']}: incomplete raw metadata")
        check(all(v.get("meaning") for v in block["metadata"]), f"Block {block['id']}: unnamed metadata")
    entity_keys = [(v["namespace"], v["id"]) for v in catalog["entities"]]
    check(len(set(entity_keys)) == len(entity_keys), "Duplicate entity identity")
    roster = {"mob": {48,49,50,51,52,53,54,55,56,57,90,91,92,93,94,95},
              "object": {1,10,11,12,50,60,61,62,63,70,71,90},
              "packet": {20,21,25,71},
              "nbt": {1,9,10,11,20,21,40,41,48,49,50,51,52,53,54,55,56,57,90,91,92,93,94,95}}
    check(set(entity_keys) == {(namespace, value) for namespace, ids in roster.items() for value in ids}, "Entity roster differs from protocol/NBT reference")
    statuses = set(catalog["statuses"])
    coverage, unresolved = [], []
    for category in ("blocks", "items", "recipes", "smelting", "entities"):
        for entry in catalog[category]:
            identity = f"{category}:{entry.get('namespace', '')}:{entry.get('key', entry.get('id'))}"
            features = {k: v for k, v in entry.items() if k == "status" or k.endswith("_status")}
            check(bool(features), f"{identity}: no coverage status")
            check(all(v in statuses for v in features.values()), f"{identity}: invalid status")
            row = {"key": identity, "name": entry.get("name", entry.get("output")), "features": features}
            coverage.append(row)
            gaps = {k: v for k, v in features.items() if v in ("partial", "missing")}
            if gaps:
                unresolved.append({**row, "features": gaps})
    return {"scope": "Registry identity/metadata/declared status audit; runtime and Java behavior remain separately tested",
            "reference_sha256": hashlib.sha256(raw).hexdigest(), "errors": errors,
            "counts": {key: len(catalog[key]) for key in ("blocks", "items", "recipes", "smelting", "entities")},
            "coverage": coverage, "unresolved": unresolved,
            "status_counts": dict(Counter(status for row in coverage for status in row["features"].values()))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / ".local/acceptance/registry-audit.json")
    args = parser.parse_args()
    report = audit()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("coverage", "unresolved")}, indent=2))
    print(f"{len(report['coverage'])} entries audited; {len(report['unresolved'])} entries retain documented partial/missing features. {args.output}")
    raise SystemExit(bool(report["errors"]))


if __name__ == "__main__":
    main()
