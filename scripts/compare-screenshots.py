#!/usr/bin/env python3
"""Compare paired PNGs at identical recorded scene state; never resize or bless baselines.

Manifest: {"pairs":[{"id":"...","category":"blocks|mobs|gui|lighting|animation",
"reference":"java.png","candidate":"rust.png","state":{...}}]}.
Paths are relative to the manifest. State must record seed, camera, tick, viewport,
assets_sha256 and settings. Captures and provenance must be supplied by the caller.
Requires Pillow. Differences fail by default; thresholds are recorded in the report.
"""
import argparse
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageChops, ImageEnhance


def compare(manifest, output, tolerance=0, allowed_fraction=0.):
    document = json.loads(manifest.read_text())
    output.mkdir(parents=True, exist_ok=True)
    categories = {"blocks", "mobs", "gui", "lighting", "animation"}
    results = []
    for index, pair in enumerate(document["pairs"]):
        result = {"id": pair["id"], "category": pair["category"], "state": pair.get("state", {})}
        try:
            missing = {"seed", "camera", "tick", "viewport", "assets_sha256", "settings"} - result["state"].keys()
            if missing:
                raise ValueError(f"Missing scene state: {sorted(missing)}")
            if pair["category"] not in categories:
                raise ValueError("Unknown screenshot category")
            paths = [manifest.parent / pair[key] for key in ("reference", "candidate")]
            result["sha256"] = [hashlib.sha256(path.read_bytes()).hexdigest() for path in paths]
            with Image.open(paths[0]) as a, Image.open(paths[1]) as b:
                if a.size != b.size or list(a.size) != result["state"]["viewport"]:
                    raise ValueError(f"Viewport mismatch {a.size}, {b.size}; resizing is not permitted")
                diff = ImageChops.difference(a.convert("RGBA"), b.convert("RGBA"))
                pixels = list(diff.getdata())
                changed = sum(max(pixel) > tolerance for pixel in pixels)
                result.update({"pixels": len(pixels), "changed_pixels": changed,
                               "changed_fraction": changed / len(pixels), "max_channel_delta": max(map(max, pixels)),
                               "passed": changed / len(pixels) <= allowed_fraction})
                if changed:
                    # Use a numeric file name so manifest IDs cannot escape output.
                    ImageEnhance.Brightness(diff.convert("RGB")).enhance(4).save(output / f"diff-{index:03}.png")
        except (OSError, ValueError, KeyError) as error:
            result.update({"passed": False, "error": str(error)})
        results.append(result)
    missing_categories = sorted(categories - {r["category"] for r in results})
    report = {"manifest_sha256": hashlib.sha256(manifest.read_bytes()).hexdigest(),
              "tolerance": tolerance, "allowed_fraction": allowed_fraction,
              "missing_categories": missing_categories, "pairs": results,
              "passed": bool(results) and not missing_categories and all(r["passed"] for r in results),
              "scope": "Comparison of supplied captures; capture provenance is asserted by the manifest, not independently established."}
    (output / "comparison.json").write_text(json.dumps(report, indent=2) + "\n")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--tolerance", type=int, default=0, choices=range(256), metavar="0..255")
    parser.add_argument("--allowed-fraction", type=float, default=0.)
    args = parser.parse_args()
    if not 0 <= args.allowed_fraction <= 1:
        parser.error("--allowed-fraction must be between zero and one")
    report = compare(args.manifest, args.output, args.tolerance, args.allowed_fraction)
    print(f"{sum(r['passed'] for r in report['pairs'])}/{len(report['pairs'])} pairs passed; missing categories: {report['missing_categories']}")
    raise SystemExit(not report["passed"])


if __name__ == "__main__":
    main()
