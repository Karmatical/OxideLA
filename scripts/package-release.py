#!/usr/bin/env python3
"""Build native launcher-compatible binaries; never publish or change Git refs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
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


def create_archive(binary, readme, destination):
    """Explicit binary and README allowlist; preserve Unix execute modes."""
    entries = [(binary.name, binary, 0o755), ("README.txt", readme, 0o644)]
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


def verify_archive(path, binary_name, expected_hash):
    hashes = {binary_name: expected_hash}
    expected = sorted([binary_name, "README.txt"])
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

The Oxide logo is embedded. On first launch the default textures
(assets/textures.zip) and the sounds, music and records (audio/resources) are
downloaded into the data folder. With no internet connection or with --offline,
add a texture pack or choose the built-in Legacypack; a custom sound path set in
the launcher is used instead of the sound download.
Not affiliated with Mojang or Microsoft.
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=TARGETS)
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--skip-build", action="store_true", help="Package an existing native release build")
    args = parser.parse_args()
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
        extension = ".zip" if platform.startswith("windows") else ".tar.gz"
        archive = public / f"Oxide-v{version}-{platform}{extension}"
        create_archive(binary, readme, archive)
        binary_hash = sha256(binary)
        verify_archive(archive, name, binary_hash)
        # Smoke-test the packaged executable from a directory outside the checkout.
        smoke_env = dict(os.environ, OXIDE_HOME=str(work / "smoke-data"))
        run(str(binary), "--version", cwd=stage, env=smoke_env)
        run(str(binary), "--username", "Launcher_Test", "--width", "1280", "--height", "800",
            "--smooth-lighting", "true", "--mute", "--help",
            cwd=stage, env=smoke_env, stdout=subprocess.PIPE)
        archive_hash = sha256(archive)
        (public / "SHA256SUMS.txt").write_text(f"{archive_hash}  {archive.name}\n", encoding="ascii")
        notes = ROOT / "RELEASE_NOTES.md"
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
            "embeddedOxideLogoSha256": sha256(ROOT / "assets/oxide-logo.png"),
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
