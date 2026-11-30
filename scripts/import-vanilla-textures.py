#!/usr/bin/env python3
"""Import local vanilla Beta PNGs into ignored project testing assets."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import zipfile

VANILLA_SHA1 = "43db9b498cb67058d2e12d394e6507722e71bb45"
PROJECT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client_jar", type=Path, help="Your original Beta 1.7.3 client JAR")
    args = parser.parse_args()
    digest = hashlib.sha1(args.client_jar.read_bytes()).hexdigest()
    if digest != VANILLA_SHA1:
        parser.error("The supplied JAR does not match the original vanilla Beta 1.7.3 client")
    destination = PROJECT / ".local/assets/vanilla-b1.7.3.zip"
    destination.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(args.client_jar) as source:
        names = sorted(n for n in source.namelist() if n.lower().endswith(".png"))
        for name in names:
            path = PurePosixPath(name)
            if path.is_absolute() or ".." in path.parts:
                parser.error(f"Unsafe texture path: {name}")
        required = {"terrain.png", "gui/gui.png", "gui/icons.png", "gui/items.png", "font/default.png", "mob/char.png"}
        if not required.issubset(names):
            parser.error("The supplied JAR lacks required Beta textures")
        temporary = destination.with_suffix(".zip.tmp")
        with zipfile.ZipFile(temporary, "w", compression=zipfile.ZIP_DEFLATED) as output:
            for name in names:
                output.writestr(name, source.read(name))
        temporary.replace(destination)
    config = PROJECT / ".local/assets-path.txt"
    config.write_text(".local/assets/vanilla-b1.7.3.zip\n")
    destination.with_suffix(".json").write_text(json.dumps({
        "purpose": "Local testing only; replace with original Oxide art for distribution",
        "version": "b1.7.3", "source_sha1": digest, "png_count": len(names),
        "bundle_sha256": hashlib.sha256(destination.read_bytes()).hexdigest(),
        "files": names,
    }, indent=2) + "\n")
    print(f"Imported {len(names)} vanilla PNGs to {destination}")
    print(f"Default test assets configured in {config}")


if __name__ == "__main__":
    main()
