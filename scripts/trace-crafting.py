#!/usr/bin/env python3
"""Generate deterministic positive and negative grids, execute original Java.

Requires JDK 11+, the unmodified Beta client, and no network or game installation changes.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def grids(reference):
    rng = random.Random(173)
    for index, recipe in enumerate(reference["recipes"]):
        for size in (2, 3):
            width, height = recipe.get("width", size), recipe.get("height", 1)
            if width > size or height > size or len(recipe["ingredients"]) > size * size:
                continue
            for mirror in (False, True):
                for oy in range(size - height + 1):
                    for ox in range(size - width + 1):
                        grid = [None] * (size * size)
                        ingredients = recipe["ingredients"]
                        if recipe["kind"] == "shaped":
                            for y in range(height):
                                for x in range(width):
                                    grid[(oy + y) * size + ox + x] = ingredients[y * width + (width - 1 - x if mirror else x)]
                        else:
                            cells = list(range(size * size))
                            rng.shuffle(cells)
                            for cell, ingredient in zip(cells, ingredients):
                                grid[cell] = ingredient
                        grid = [None if v is None else (v["id"], 1, max(0, v["damage"])) for v in grid]
                        key = f"recipe{index:03}-{size}-{int(mirror)}-{ox}-{oy}"
                        yield key, size, grid
                        # Compare rejection/alternative matches with an extra ingredient.
                        changed = list(grid)
                        changed[next((i for i, v in enumerate(grid) if v is None), 0)] = (1, 1, 0)
                        yield key + "-extra", size, changed
    pool = [None, (1, 1, 0), (5, 1, 0), (17, 1, 2), (280, 1, 0), (351, 1, 4), (35, 1, 7)]
    for index in range(512):
        size = rng.choice((2, 3))
        yield f"random{index:03}", size, [rng.choice(pool) for _ in range(size * size)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("jar", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / ".local/reference/vanilla-crafting.tsv")
    args = parser.parse_args()
    jar = args.jar.resolve()
    if hashlib.sha1(jar.read_bytes()).hexdigest() != "43db9b498cb67058d2e12d394e6507722e71bb45":
        parser.error("Reference JAR hash does not match vanilla Beta 1.7.3")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    work = ROOT / ".local/reference/crafting-classes"
    work.mkdir(parents=True, exist_ok=True)
    source = work / "grids.tsv"
    reference = json.loads((ROOT / "data/beta-reference.json").read_text())
    rows = [f"{key}\t{size}\t" + ";".join("-" if v is None else ":".join(map(str, v)) for v in grid)
            for key, size, grid in grids(reference)]
    source.write_text("\n".join(rows) + "\n")
    subprocess.run(["javac", "-d", str(work), str(ROOT / "scripts/TraceVanillaCrafting.java")], check=True)
    with args.output.open("w") as output:
        subprocess.run(["java", "-cp", str(work) + os.pathsep + str(jar), "TraceVanillaCrafting", str(jar), str(source)], stdout=output, check=True)
    print(f"Executed {len(rows)} original-Java grids -> {args.output}")


if __name__ == "__main__":
    main()
