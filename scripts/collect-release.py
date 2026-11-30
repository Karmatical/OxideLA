#!/usr/bin/env python3
"""Combine all four CI packages without uploading source or private provenance."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path, PurePosixPath
import shutil
import tarfile
import tomllib
import zipfile

spec = importlib.util.spec_from_file_location("release_packaging", Path(__file__).with_name("package-release.py"))
packaging = importlib.util.module_from_spec(spec)
spec.loader.exec_module(packaging)


def verify_resources(path, platform, expected):
    binary = "oxide-client.exe" if platform.startswith("windows") else "oxide-client"
    with (zipfile.ZipFile(path) if platform.startswith("windows") else tarfile.open(path)) as archive:
        def read(name):
            return archive.read(name) if isinstance(archive, zipfile.ZipFile) else archive.extractfile(name).read()

        try:
            manifest_bytes = read("RESOURCE_MANIFEST.json")
            manifest = json.loads(manifest_bytes)
            audio = manifest["audioFiles"]
            if manifest["sourceArchiveSha256"] != expected["sha256"] or len(audio) != expected["audio_files"]:
                raise ValueError("Missing or incorrect audited audio inventory")
            if any(not name.startswith("audio/resources/") or ".." in PurePosixPath(name).parts
                   or "\\" in name or ":" in name for name in audio):
                raise ValueError("Unexpected audio resource path")
            hashes = {**audio, "RESOURCE_MANIFEST.json": hashlib.sha256(manifest_bytes).hexdigest()}
            binary_hash = hashlib.sha256(read(binary)).hexdigest()
            sizes = sum(len(read(name)) for name in audio)
            if sizes != expected["audio_bytes"]:
                raise ValueError("Bundled audio size does not match the audited input")
        except (KeyError, AttributeError, json.JSONDecodeError) as error:
            raise ValueError(f"Incomplete resource bundle: {path.name}") from error
    packaging.verify_archive(path, binary, binary_hash, hashes)
    return manifest


def collect(downloads, destination, version, resource_spec=None):
    if destination.exists():
        raise ValueError(f"Refusing to replace existing attachments: {destination}")
    if resource_spec is None:
        resource_spec = json.loads((packaging.ROOT / "data/release-resources.json").read_text(encoding="utf-8"))
    packages, notes, manifests = [], [], []
    for platform in packaging.TARGETS.values():
        folder = downloads / f"release-{platform}"
        extension = ".zip" if platform.startswith("windows") else ".tar.gz"
        name = f"Oxide-v{version}-{platform}{extension}"
        path = folder / name
        digest = packaging.sha256(path)
        if (folder / "SHA256SUMS.txt").read_text(encoding="ascii").strip() != f"{digest}  {name}":
            raise ValueError(f"Checksum mismatch: {name}")
        manifests.append(verify_resources(path, platform, resource_spec))
        packages.append((path, digest))
        # Windows checkouts may use CRLF; compare the actual wording across hosts.
        notes.append((folder / "RELEASE_NOTES.md").read_text(encoding="utf-8").encode("utf-8"))
    if len(set(notes)) != 1:
        raise ValueError("Platform release notes do not agree")
    if any(manifest != manifests[0] for manifest in manifests[1:]):
        raise ValueError("Platforms must contain identical audio and embedded texture/logo manifests")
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
