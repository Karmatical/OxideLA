#!/usr/bin/env python3
"""Create deterministic, disposable McRegion fixtures; refuses existing output directories."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1]


def string(value):
    raw = value.encode("utf-8")
    return struct.pack(">H", len(raw)) + raw


def payload(kind, value):
    if kind in (1, 2, 3, 4, 5, 6):
        return struct.pack({1: ">b", 2: ">h", 3: ">i", 4: ">q", 5: ">f", 6: ">d"}[kind], value)
    if kind == 7:
        return struct.pack(">i", len(value)) + bytes(value)
    if kind == 8:
        return string(value)
    if kind == 9:
        subtype, values = value
        return bytes([subtype]) + struct.pack(">i", len(values)) + b"".join(payload(subtype, v) for v in values)
    if kind == 10:
        return b"".join(bytes([kind]) + string(key) + payload(kind, value) for key, (kind, value) in value.items()) + b"\0"
    raise ValueError(kind)


def nbt(value):
    return b"\x0a\0\0" + payload(10, value)


def entity(row):
    result = {"id": (8, row["id"]), "Pos": (9, (6, row["position"])),
              "Motion": (9, (6, [0., 0., 0.])), "Rotation": (9, (5, [0., 0.])),
              "FallDistance": (5, 0.), "Fire": (2, -1), "Air": (2, 300), "OnGround": (1, 1)}
    if row["id"] == "Minecart":
        result["Type"] = (3, row.get("type", 0))
    if row["id"] == "Sheep":
        result.update({"Color": (1, row.get("color", 0)), "Sheared": (1, 0), "Health": (2, 8), "HurtTime": (2, 0), "DeathTime": (2, 0), "AttackTime": (2, 0)})
    return result


def tile(row):
    x, y, z = row["position"]
    result = {"id": (8, row["id"]), "x": (3, x), "y": (3, y), "z": (3, z)}
    if "items" in row:
        result["Items"] = (9, (10, [{"Slot": (1, slot), "id": (2, id_), "Count": (1, count), "Damage": (2, damage)} for slot, id_, count, damage in row["items"]]))
    if row["id"] == "Furnace":
        result.update({"BurnTime": (2, 0), "CookTime": (2, 0)})
    if row["id"] == "Sign":
        result.update({f"Text{i+1}": (8, line) for i, line in enumerate(row["text"])})
    return result


def build(output):
    output.mkdir(parents=True, exist_ok=False)
    scenes_raw = (ROOT / "data/regression-scenes.json").read_bytes()
    scenes = json.loads(scenes_raw)
    base_ids, base_sky = bytearray(32768), bytearray(16384)
    for column in range(256):
        start = column * 128
        base_ids[start:start+64] = bytes([7]) + bytes([1])*59 + bytes([3])*3 + bytes([2])
        base_sky[(start+64)//2:(start+128)//2] = bytes([255])*32
    for scene in scenes["worlds"]:
        world = output / scene["name"]
        world.mkdir()
        info = {"RandomSeed": (4, scenes["seed"]), "SpawnX": (3, 0), "SpawnY": (3, 64), "SpawnZ": (3, 0),
                "Time": (4, 6000), "LastPlayed": (4, 0), "SizeOnDisk": (4, 0), "LevelName": (8, "Oxide " + scene["name"]),
                "version": (3, 19132), "rainTime": (3, 120000), "raining": (1, 0), "thunderTime": (3, 120000), "thundering": (1, 0)}
        (world / "level.dat").write_bytes(gzip.compress(nbt({"Data": (10, info)}), mtime=0))
        blocks = list(scene["blocks"])
        for x0, y, z0, x1, z1 in scene.get("basins", []):
            for x in range(x0, x1+1):
                for z in range(z0, z1+1):
                    blocks.append([x, y, z, 1, 0])
                    if x in (x0, x1) or z in (z0, z1):
                        blocks.append([x, y+1, z, 1, 0])
        for x0, y, z0, x1, z1 in scene.get("fill_water", []):
            blocks.extend([x, y, z, 9, 0] for x in range(x0, x1+1) for z in range(z0, z1+1))
        regions = {}
        # Cover the Java server's spawn preparation square so test startup need
        # not generate hundreds of unrelated chunks around the fixture.
        for cx in range(-13, 14):
            for cz in range(-13, 14):
                ids, data, sky = bytearray(base_ids), bytearray(16384), bytearray(base_sky)
                for x, y, z, id_, metadata in blocks:
                    if (x // 16, z // 16) == (cx, cz):
                        index = ((x % 16) * 16 + z % 16) * 128 + y
                        ids[index] = id_
                        data[index//2] = (data[index//2] & ~(15 << ((index%2)*4))) | metadata << ((index%2)*4)
                entities = [entity(v) for v in scene.get("entities", []) if (int(v["position"][0]) // 16, int(v["position"][2]) // 16) == (cx, cz)]
                tiles = [tile(v) for v in scene.get("tiles", []) if (v["position"][0] // 16, v["position"][2] // 16) == (cx, cz)]
                level = {"xPos": (3, cx), "zPos": (3, cz), "LastUpdate": (4, 6000), "Blocks": (7, ids), "Data": (7, data),
                         "SkyLight": (7, sky), "BlockLight": (7, bytes(16384)), "HeightMap": (7, bytes([64])*256),
                         "TerrainPopulated": (1, 1), "Entities": (9, (10, entities)), "TileEntities": (9, (10, tiles))}
                compressed = zlib.compress(nbt({"Level": (10, level)}))
                record = struct.pack(">i", len(compressed)+1) + b"\x02" + compressed
                sectors = (len(record)+4095)//4096
                region = regions.setdefault((cx//32, cz//32), [bytearray(8192), bytearray()])
                offset = 2 + len(region[1])//4096
                index = (cx % 32 + (cz % 32)*32)*4
                region[0][index:index+4] = struct.pack(">I", (offset << 8) | sectors)
                region[1].extend(record + bytes(sectors*4096-len(record)))
        (world / "region").mkdir()
        for (rx, rz), (header, data) in regions.items():
            (world / "region" / f"r.{rx}.{rz}.mcr").write_bytes(header + data)
        (world / "fixture.json").write_text(json.dumps(scene, indent=2) + "\n")
    checksums = {str(path.relative_to(output)): hashlib.sha256(path.read_bytes()).hexdigest() for path in sorted(output.rglob("*")) if path.is_file()}
    manifest = {"scene_sha256": hashlib.sha256(scenes_raw).hexdigest(), "files": checksums,
                "validation": "Generated fixtures; live Java loading, mechanics and save checks require the acceptance run."}
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / ".local/regression-worlds")
    args = parser.parse_args()
    manifest = build(args.output)
    print(f"Created five disposable worlds ({len(manifest['files'])} files) in {args.output}")


if __name__ == "__main__":
    main()
