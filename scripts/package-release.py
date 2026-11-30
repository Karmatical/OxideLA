#!/usr/bin/env python3
"""Build native launcher-compatible binaries; never publish or change Git refs."""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import tarfile
import tempfile
import zipfile
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parent.parent
TARGETS = {
    "x86_64-pc-windows-msvc": "windows-x86_64",
    "x86_64-unknown-linux-gnu": "linux-x86_64",
    "x86_64-apple-darwin": "macos-x86_64",
    "aarch64-apple-darwin": "macos-aarch64",
}


def run(*args, cwd=ROOT, **kwargs):
    return subprocess.run(args, cwd=cwd, check=True, **kwargs)


def output(*args):
    return run(*args, stdout=subprocess.PIPE, text=True).stdout.strip()


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def stage_audio(source, stage, expected):
    if sha256(source) != expected["sha256"]:
        raise ValueError("Resource archive does not match data/release-resources.json")
    files = {}
    with zipfile.ZipFile(source) as archive:
        entries = archive.infolist()
        if len(entries) > 20000 or sum(e.file_size for e in entries) > 512 * 1024 * 1024:
            raise ValueError("Resource archive exceeds packaging limits")
        for entry in entries:
            if entry.is_dir():
                continue
            path = PurePosixPath(entry.filename)
            if path.is_absolute() or ".." in path.parts or "\\" in entry.filename or ":" in entry.filename:
                raise ValueError("Unsafe resource archive path")
            if (entry.external_attr >> 16) & 0o170000 == 0o120000:
                raise ValueError("Resource archive links are not supported")
            if len(path.parts) < 3 or path.parts[0] != "resources":
                raise ValueError("Expected a resources/ archive root")
            if path.suffix.lower() not in {".ogg", ".wav"}:
                continue
            if path.parts[1] not in {"newsound", "sound", "music", "newmusic", "streaming"}:
                raise ValueError("Unexpected audio resource category")
            name = "audio/" + path.as_posix()
            if name in files:
                raise ValueError("Duplicate resource entry")
            data = archive.read(entry)
            if not data.startswith(b"OggS" if path.suffix.lower() == ".ogg" else b"RIFF"):
                raise ValueError("Resource is not a supported audio file")
            destination = stage / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(data)
            files[name] = destination
    if len(files) != expected["audio_files"] or sum(p.stat().st_size for p in files.values()) != expected["audio_bytes"]:
        raise ValueError("Bundled audio does not match the audited resource inventory")
    return files


def create_archive(binary, readme, destination, resources=None):
    """Explicit binary, README and audited resource allowlist; preserve Unix execute modes."""
    entries = [(binary.name, binary, 0o755), ("README.txt", readme, 0o644)]
    entries.extend((name, path, 0o644) for name, path in sorted((resources or {}).items()))
    if destination.name.endswith(".zip"):
        with zipfile.ZipFile(destination, "x", compression=zipfile.ZIP_DEFLATED) as archive:
            for name, path, _ in entries:
                archive.write(path, name)
    else:
        with tarfile.open(destination, "x:gz") as archive:
            for name, path, mode in entries:
                info = archive.gettarinfo(path, arcname=name)
                info.mode, info.uid, info.gid = mode, 0, 0
                info.uname = info.gname = ""
                with path.open("rb") as stream:
                    archive.addfile(info, stream)


def verify_archive(path, binary_name, expected_hash, resources=None):
    hashes = {binary_name: expected_hash, **(resources or {})}
    expected = sorted([binary_name, "README.txt", *(resources or {})])
    if path.name.endswith(".zip"):
        with zipfile.ZipFile(path) as archive:
            if sorted(archive.namelist()) != expected:
                raise ValueError("Unexpected files in release archive")
            for name, digest in hashes.items():
                if hashlib.sha256(archive.read(name)).hexdigest() != digest:
                    raise ValueError(f"Packaged file checksum mismatch: {name}")
    else:
        with tarfile.open(path) as archive:
            if sorted(archive.getnames()) != expected or not all(entry.isfile() for entry in archive.getmembers()):
                raise ValueError("Unexpected files in release archive")
            if archive.getmember(binary_name).mode & 0o111 != 0o111:
                raise ValueError("Packaged binary is not executable")
            for name, digest in hashes.items():
                if hashlib.sha256(archive.extractfile(name).read()).hexdigest() != digest:
                    raise ValueError(f"Packaged file checksum mismatch: {name}")


def release_readme(version, platform):
    return f"""Oxide Client v{version}
{platform} | Minecraft Beta 1.7.3 (protocol 14)
Downloads: https://github.com/OldSchoolMinecraft/Oxide/releases

Use the Oxide Launcher to install, choose your username and configure launch settings.
Launcher source: https://github.com/OldSchoolMinecraft/Oxide-Launcher
Manual launch: oxide-client --username YourName (oxide-client.exe on Windows).
Run with --help for launch options. Native singleplayer needs no Java installation.
Online-mode account authentication is not implemented; use offline-mode servers.

Graphics: DirectX 12, Vulkan or OpenGL on Windows; Metal on macOS; Vulkan or OpenGL (EGL) on Linux.
Linux requires glibc 2.35 or newer, ALSA, X11/Wayland and a Vulkan or OpenGL (EGL) driver.
macOS packages are ad-hoc signed, not Developer ID signed or notarized.
Saved login passwords are unavailable on macOS; ordinary manual login works.
Linux saved passwords require secret-tool and a running Secret Service keyring.

Launcher game data: its stable game directory (OXIDE_HOME).
Manual Windows data: %LOCALAPPDATA%/OxideClient
Manual macOS data: ~/Library/Application Support/OxideClient
Manual Linux data: $XDG_DATA_HOME/oxide-client or ~/.local/share/oxide-client
Existing HydraClient/hydra-client data folders and HYDRA_HOME are still used.
Do not move old saves automatically: back them up before migrating installations.

Textures and the Oxide logo are embedded. Sounds, music and records are bundled
in audio/resources beside the executable and load automatically. Leave the
launcher's sound path empty to use this bundle; a custom path overrides it.
RESOURCE_MANIFEST.json records the bundled file hashes. Extract the entire archive.
This development build embeds Beta textures; custom replacement art remains outstanding.
Not affiliated with Mojang or Microsoft.
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=TARGETS)
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--resources", type=Path, default=Path(os.environ.get("OXIDE_RESOURCE_ARCHIVE", ROOT / ".local/release-inputs/resources.zip")))
    parser.add_argument("--skip-build", action="store_true", help="Package an existing native release build")
    args = parser.parse_args()
    if not args.resources.is_file():
        parser.error("Audio resources are required; supply --resources resources.zip or OXIDE_RESOURCE_ARCHIVE")
    resource_spec = json.loads((ROOT / "data/release-resources.json").read_text(encoding="utf-8"))
    if sha256(args.resources) != resource_spec["sha256"]:
        parser.error("Resources do not match the audited release resource archive")
    host = next(line.removeprefix("host: ") for line in output("rustc", "-vV").splitlines() if line.startswith("host: "))
    target = args.target or host
    if target not in TARGETS or host != target:
        parser.error("Build on a native supported runner; target must match the Rust host")
    metadata = json.loads(output("cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"))
    package = next(p for p in metadata["packages"] if p["name"] == "oxide-client")
    version, platform = package["version"], TARGETS[target]
    release = args.output_dir or ROOT / ".local" / "releases" / f"v{version}" / platform
    release = release.resolve()
    if release.exists():
        parser.error(f"Refusing to replace an existing release directory: {release}")
    if not args.skip_build:
        run("cargo", "build", "--release", "--locked", "--target", target, "-p", "oxide-client")
    name = "oxide-client.exe" if platform.startswith("windows") else "oxide-client"
    built = Path(metadata["target_directory"]) / target / "release" / name
    if output(str(built), "--version") != f"oxide-client {version}":
        raise RuntimeError("Executable version does not match Cargo.toml")
    if platform.startswith("windows"):
        env = dict(os.environ, OXIDE_VERIFY_BINARY=str(built))
        result = run("powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                     "$v=(Get-Item -LiteralPath $env:OXIDE_VERIFY_BINARY).VersionInfo; Write-Output $v.ProductVersion; Write-Output $v.FileVersion",
                     env=env, stdout=subprocess.PIPE, text=True)
        if result.stdout.splitlines() != [version, version]:
            raise RuntimeError("Windows product/file version does not match Cargo.toml")
    release.parent.mkdir(parents=True, exist_ok=True)
    # Only rename a complete, verified preparation into its immutable destination.
    with tempfile.TemporaryDirectory(prefix="oxide-release-", dir=release.parent) as temporary:
        work = Path(temporary)
        public, stage = work / "public", work / "stage"
        public.mkdir()
        stage.mkdir()
        binary = stage / name
        shutil.copy2(built, binary)
        if platform.startswith("macos"):
            run("codesign", "--force", "--sign", "-", str(binary))
            run("codesign", "--verify", "--strict", str(binary))
        readme = stage / "README.txt"
        readme.write_text(release_readme(version, platform), encoding="utf-8")
        resources = stage_audio(args.resources, stage, resource_spec)
        resource_hashes = {name: sha256(path) for name, path in resources.items()}
        resource_manifest = {
            "sourceArchiveSha256": resource_spec["sha256"],
            "audioFiles": resource_hashes,
            "embeddedTexturesSha256": sha256(ROOT / "assets/textures.zip"),
            "embeddedOxideLogoSha256": sha256(ROOT / "assets/oxide-logo.png"),
        }
        manifest = stage / "RESOURCE_MANIFEST.json"
        manifest.write_text(json.dumps(resource_manifest, indent=2, sort_keys=True), encoding="utf-8")
        resources[manifest.name] = manifest
        resource_hashes[manifest.name] = sha256(manifest)
        extension = ".zip" if platform.startswith("windows") else ".tar.gz"
        archive = public / f"Oxide-v{version}-{platform}{extension}"
        create_archive(binary, readme, archive, resources)
        binary_hash = sha256(binary)
        verify_archive(archive, name, binary_hash, resource_hashes)
        # Smoke-test the packaged executable from a directory outside the checkout.
        smoke_env = dict(os.environ, OXIDE_HOME=str(work / "smoke-data"))
        run(str(binary), "--version", cwd=stage, env=smoke_env)
        run(str(binary), "--username", "Launcher_Test", "--width", "1280", "--height", "800",
            "--smooth-lighting", "true", "--mute", "--help",
            cwd=stage, env=smoke_env, stdout=subprocess.PIPE)
        archive_hash = sha256(archive)
        (public / "SHA256SUMS.txt").write_text(f"{archive_hash}  {archive.name}\n", encoding="ascii")
        notes = ROOT / "docs" / "RELEASE_NOTES.md"
        notes_text = notes.read_text(encoding="utf-8")
        if not (notes_text.startswith(f"# Oxide v{version}\n") or f"Oxide-v{version}-" in notes_text):
            raise ValueError("Release notes version does not match Cargo.toml")
        shutil.copy2(notes, public / "RELEASE_NOTES.md")
        provenance = {
            "version": version, "target": target, "releaseRepository": "OldSchoolMinecraft/Oxide",
            "builtAtUtc": datetime.now(timezone.utc).isoformat(),
            "sourceCommit": output("git", "rev-parse", "HEAD"),
            "sourceStatus": output("git", "status", "--porcelain").splitlines(),
            "rustc": output("rustc", "-vV"), "cargoLockSha256": sha256(ROOT / "Cargo.lock"),
            "executableSha256": binary_hash, "archive": archive.name, "archiveSha256": archive_hash,
            "resourceArchiveSha256": resource_spec["sha256"], "audioFiles": len(resource_manifest["audioFiles"]),
        }
        (work / "build-provenance.private.json").write_text(json.dumps(provenance, indent=2), encoding="utf-8")
        # Include untracked source inputs too; git diff alone misses new artwork and workflows.
        paths = run("git", "ls-files", "--cached", "--others", "--exclude-standard", "-z",
                    stdout=subprocess.PIPE).stdout.decode("utf-8").split("\0")
        with tarfile.open(work / "source-snapshot.private.tar.gz", "w:gz") as snapshot:
            for relative in sorted(set(paths) - {""}):
                path = ROOT / relative
                if path.is_file():
                    snapshot.add(path, arcname=relative, recursive=False)
        (work / "source-changes.private.patch").write_bytes(run("git", "diff", "--binary", "HEAD", stdout=subprocess.PIPE).stdout)
        shutil.move(str(work), release)
    print(f"Prepared v{version}: {release}")
    print("Only public/ contains release attachments. Keep *.private.* and stage/ private.")


if __name__ == "__main__":
    main()
