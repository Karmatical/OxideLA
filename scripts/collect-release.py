#!/usr/bin/env python3
"""Combine all four CI packages without uploading source or private provenance."""
import argparse
import hashlib
import importlib.util
from pathlib import Path
import shutil
import tarfile
import tomllib
import zipfile

spec = importlib.util.spec_from_file_location("release_packaging", Path(__file__).with_name("package-release.py"))
packaging = importlib.util.module_from_spec(spec)
spec.loader.exec_module(packaging)


def verify_package(path, platform):
    binary = "oxide-client.exe" if platform.startswith("windows") else "oxide-client"
    try:
        with (zipfile.ZipFile(path) if platform.startswith("windows") else tarfile.open(path)) as archive:
            data = archive.read(binary) if isinstance(archive, zipfile.ZipFile) else archive.extractfile(binary).read()
    except (KeyError, AttributeError) as error:
        raise ValueError(f"Missing executable: {path.name}") from error
    packaging.verify_archive(path, binary, hashlib.sha256(data).hexdigest())


def collect(downloads, destination, version):
    if destination.exists():
        raise ValueError(f"Refusing to replace existing attachments: {destination}")
    packages, notes = [], []
    for platform in packaging.TARGETS.values():
        folder = downloads / f"release-{platform}"
        extension = ".zip" if platform.startswith("windows") else ".tar.gz"
        name = f"Oxide-v{version}-{platform}{extension}"
        path = folder / name
        digest = packaging.sha256(path)
        if (folder / "SHA256SUMS.txt").read_text(encoding="ascii").strip() != f"{digest}  {name}":
            raise ValueError(f"Checksum mismatch: {name}")
        verify_package(path, platform)
        packages.append((path, digest))
        # Windows checkouts may use CRLF; compare the actual wording across hosts.
        notes.append((folder / "RELEASE_NOTES.md").read_text(encoding="utf-8").encode("utf-8"))
    if len(set(notes)) != 1:
        raise ValueError("Platform release notes do not agree")
    destination.mkdir(parents=True)
    for path, _ in packages:
        shutil.copy2(path, destination / path.name)
    (destination / "RELEASE_NOTES.md").write_bytes(notes[0])
    (destination / "SHA256SUMS.txt").write_text(
        "".join(f"{digest}  {path.name}\n" for path, digest in packages), encoding="ascii")
    return packages


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("downloads", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    for path, digest in collect(args.downloads, args.destination, version):
        print(f"{digest}  {path.name}")
