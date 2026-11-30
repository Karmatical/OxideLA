# Binary releases

Source and binary downloads both live in
<https://github.com/OldSchoolMinecraft/Oxide>. Build scripts and CI do not
publish releases or change Git refs.

## Version and launcher contract

Launchers may pass `--graphics-backend auto`, `--graphics-backend vulkan`,
`--graphics-backend dx12` (Windows), or `--graphics-backend opengl` (Windows and
Linux). Omit the argument to use the saved
Renderer preference in Video Settings. An explicit argument overrides that
preference for the run without rewriting it. Auto uses platform fallback and
`WGPU_BACKEND` restrictions. Explicit Vulkan, DX12, and OpenGL choices take priority over
`WGPU_BACKEND` and report an error if unavailable. Menu changes require a client
restart. On macOS, Auto retains Metal fallback.

`[workspace.package].version` in Cargo.toml is authoritative for the CLI, menu,
Windows file version strings and package names. Development builds use the
`-dev.N` prerelease suffix, starting at `1.1.0-dev.1`. Increment `N` for each
new dev build of the same version. The published release is **0.2.1**, tag
**v0.2.1**. Never replace a published version. After changing Cargo.toml run
`cargo check` to update Cargo.lock before building with `--locked`.

The Oxide Launcher reads the latest **stable, published**
release from OldSchoolMinecraft/Oxide. Drafts/prereleases are not auto-installed. Publish
exactly one archive per OS/CPU, with exactly one `oxide-client` executable:

| Platform | Target | Archive |
| --- | --- | --- |
| Windows x86_64 | `x86_64-pc-windows-msvc` | `Oxide-v0.2.1-windows-x86_64.zip` |
| Linux x86_64 | `x86_64-unknown-linux-gnu` | `Oxide-v0.2.1-linux-x86_64.tar.gz` |
| Intel Mac | `x86_64-apple-darwin` | `Oxide-v0.2.1-macos-x86_64.tar.gz` |
| Apple Silicon | `aarch64-apple-darwin` | `Oxide-v0.2.1-macos-aarch64.tar.gz` |

Do not also upload raw binaries or platform-named launcher archives: multiple
matches prevent game installation. Distribute the launcher separately. Archive
and executable names match its existing selectors; no new manifest is needed.

Launcher launch arguments already match the client. Its `OXIDE_HOME`
environment variable points at the stable absolute `game` directory, keeping
worlds, options, texture packs and caches across binary updates. Launchers
built before the rename to Oxide set `HYDRA_HOME` and look for a `hydra-client`
executable: the client still reads `HYDRA_HOME` when `OXIDE_HOME` is unset, but
the launcher's executable finder must accept `oxide-client` before it can install
a build from this version on. Standalone defaults are
`%LOCALAPPDATA%/OxideClient` on Windows,
`~/Library/Application Support/OxideClient` on macOS, and
`$XDG_DATA_HOME/oxide-client` or `~/.local/share/oxide-client` on Linux.
While no such folder exists, the client keeps using a `HydraClient` (or Linux
`hydra-client`) folder from before the rename in the same place, without moving it.
Old manually installed data is not migrated automatically: back up and copy the
wanted saves/settings into the launcher's game directory first.

## Native builds

Use Rust **1.97.1**, Python **3.11+**, and native platform build tools.
PowerShell 7 on Windows:

```powershell
cargo test --locked --workspace --all-targets
./scripts/Build-Release.ps1
```

Bash on Linux/macOS:

```sh
cargo test --locked --workspace --all-targets
bash scripts/build-release.sh
```

Both wrappers call one Python implementation. Optional flags:
`-Target`/`--target`, `-OutputDir`/`--output-dir`, `-SkipBuild`/`--skip-build`,
and `-Resources`/`--resources` for the audited resources.zip.
The target must match the native Rust host. Output:
`.local/releases/v<version>/<platform>/`; an existing directory is not replaced.
Each archive includes the executable, user README, RESOURCE_MANIFEST.json and
224 audited Oggs under audio/resources/. Textures and the Oxide logo are embedded.
No source, PDBs, personal settings, worlds or unrelated resource files are packaged.

Only **public/** contains upload attachments: archive, SHA256SUMS.txt and notes.
Keep stage/, build-provenance.private.json, source-snapshot.private.tar.gz and
source-changes.private.patch private. The snapshot includes untracked source
inputs; git diff alone misses new artwork/workflows. Packaging checks versions,
archive allowlists, every bundled audio hash, Unix executable modes and hashes, and smoke-tests the CLI
outside the checkout. Also inspect Windows file properties and GPU startup.

Linux builds use Ubuntu 22.04 (glibc 2.35 baseline) with ALSA, udev, X11/Wayland,
xkbcommon and Vulkan libraries. A desktop driver with Vulkan or OpenGL through EGL is required at runtime.
macOS enables Metal, targets macOS 12+, and is ad-hoc signed; it is not Developer
ID signed or notarized. Real GUI launch on each Mac architecture still needs
validation. macOS saves auto-login passwords in Keychain and may ask the user
to approve access. Linux uses an owner-only local file.

## Shared resource input

Resource bytes remain outside Git in ignored `.local/release-inputs/resources.zip`.
The default pack is the previously audited local resources.zip; its SHA-256 and
224-file/26,212,972-byte audio inventory are recorded in data/release-resources.json.
Pass another location with -Resources/--resources or OXIDE_RESOURCE_ARCHIVE.
Missing or mismatched inputs fail packaging rather than creating a silent build.
Only supported Ogg/WAV files from the recognized legacy audio categories ship;
unused .mus files and unrelated PNGs in the resource input are excluded.

For CI, make that exact resources.zip available at an HTTPS URL readable by the
runners and set the source repository variable OXIDE_RESOURCE_URL (or the manual
workflow resources_url input). fetch-release-resources.py verifies its pinned
SHA-256 before packaging. This input must be made available before running the
four-platform workflow; no resource archive has been uploaded or published here.
The launcher preserves archive directories, and the client auto-detects
`audio/resources` beside its executable. Leave the launcher sound override empty.
Every archive contains RESOURCE_MANIFEST.json with all audio hashes and embedded
texture/logo hashes. No installation-specific resource path is needed at runtime.

## GitHub build workflow

After explicit authorization, commit and push the complete intended source
changes to a `release/*` branch in the repository; that branch push
starts the native builds. Alternatively, run **Actions > Build release packages
> Run workflow** against the intended source ref. The workflow must be present
on the default branch to appear for manual dispatch. It uses Windows 2022,
Ubuntu 22.04, Intel macOS 15 and Apple Silicon macOS 15 runners, tests each native
build, packages it, and combines the four verified packages into the
**oxide-release-attachments** artifact. Only public/ files are uploaded. The
workflow has read-only repository permission and never publishes.

Extract the Actions artifact wrapper ZIP; upload its four individual game
archives, not the wrapper. The collector rejects incomplete or checksum-mismatched
platform sets and produces combined SHA256SUMS.txt and identical release notes.
Before collecting, it opens every Windows/Linux/Intel Mac/Apple Silicon archive,
requires the complete audited audio inventory, verifies each clip hash and Unix
executable permissions, and requires identical resource/texture/logo manifests
across all four packages. Missing, corrupted or differing audio fails the entire
collection even when an archive checksum has been regenerated.

Packaging tests: `python scripts/test-release-packaging.py`.
From the launcher checkout, set OXIDE_RELEASE_ARCHIVE to a native archive's
absolute path, then run:
`cargo test --locked prepared_client_archive_matches_launcher_contract -- --ignored`.
It tests the launcher's actual matcher, extractor and executable finder without
opening a window or requiring a published release.

## Publish after review

1. Confirm v0.2.1 does not already exist in the repository.
2. Complete all native builds and desktop/GPU smoke tests. Review the bundled legacy audio and embedded
   development Beta textures in assets/README.md; custom replacement art remains
   outstanding.
3. Create a draft at <https://github.com/OldSchoolMinecraft/Oxide/releases/new>,
   tagging v0.2.1 against the commit the archives were built from.
4. Paste docs/RELEASE_NOTES.md, recording actual platform validation accurately.
   Attach only the four archives and combined SHA256SUMS.txt.
5. Review concrete notes and attachments before publishing. Prereleases allow
   manual testing but are ignored by the current launcher's latest endpoint.
6. After a stable release, check hashes and Install & play on each platform.
   Record the URL with private provenance.

Prepared workflows do not imply that unrun macOS/Linux builds or GUI tests passed.

## Local validation (2026-11-15)

- Windows v0.2.0 MSVC release compiled; CLI, Windows product/file versions and
  archive hashes checked. Packaged binary started on AMD Radeon RX 6900 XT DX12
  outside the source checkout and produced the inspected startup snapshot.
- Client workspace tests: 409 passed, 80 ignored. Packaging tests: 4 passed;
  workflow matrix/YAML and both shell wrappers parsed successfully.
- Launcher tests: 10 passed; actual Windows game archive matcher/extraction/CLI
  integration test passed separately. Launcher format/strict Clippy pass.
- Client formatting/strict Clippy remain blocked by existing repository findings.
  The previously recorded full renderer run passed 56/57, with the existing
  entity-camera mesh-comparison failure; no new full native GPU run is claimed.
- Linux, Intel Mac and Apple Silicon compilation/desktop validation have not run.
  The prepared source workflow must be committed/pushed and dispatched first.

Audio bundle validation (2026-11-15): rebuilt Windows archive includes 224 Oggs
plus embedded textures/logo (32,691,841 bytes total ZIP). Every bundled file hash
was verified, all 224 Oggs decoded with the client's decoder, and portable sound,
music and record discovery passed without an external installation path. The
launcher's archive extraction test verified every preserved audio file hash.
Linux/macOS packages require the same audited input through OXIDE_RESOURCE_URL
when their native workflow runs; those builds remain pending.

Cross-platform resource collection validation (2026-11-15): five packaging tests
pass, including nine missing/corrupt/different-audio cases across Linux, Intel Mac
and Apple Silicon. These use synthetic archive fixtures; they do not claim native
macOS/Linux compilation. The actual Windows audio archive also passed the new
collector resource verification.

## Published Windows release

[Oxide v0.2.0](https://github.com/OldSchoolMinecraft/Oxide/releases/tag/v0.2.0) was published
on 2026-11-15 with the Windows x86_64 ZIP (including embedded textures and 224
bundled audio files), SHA256SUMS.txt and RELEASE_NOTES.md. Every public download
was re-downloaded and SHA-256 verified, and the launcher's public latest endpoint
selects this release. No client source or private provenance was uploaded.
Release notes explicitly identify Windows as the only currently available platform;
Linux and both Mac packages remain pending native builds and validation.

## v0.2.1 native CI input

The audited resources.zip was hosted as a private release asset in the development repository,
outside Git. The repository variable OXIDE_RESOURCE_URL points to its GitHub API
asset URL. Only the resource-fetch step receives the workflow's read-only token;
it authenticates to that repository's asset endpoint and drops Authorization on
redirects to the signed download. The pinned SHA-256 is checked after download.
A dedicated release branch triggered all four native jobs.
The public Oxide release receives only validated game archives and their checksum/notes.

## Published cross-platform v0.2.1 (2026-11-15)

[Oxide v0.2.1](https://github.com/OldSchoolMinecraft/Oxide/releases/tag/v0.2.1) includes all
four native platform archives, SHA256SUMS.txt and the user's approved release notes.
All four native build/test/audio jobs passed at source commit
`2f0ed8c13ed7080b187e82a2d8a23ac6a1a0fbf3` (build run 43737352877).
The initial collection step found Windows CRLF versus Unix LF in otherwise equal
notes. Collection commit `d8b5c3ab1c0ef8e8bd78730c45b34adb74dbdfd7` normalizes line
endings, preserves wording checks, and uses the user-supplied notes. Its collection
run 43739974373 passed without rebuilding or changing the native executables.

Every archive was independently checked for the correct PE/ELF/Mach-O CPU header,
Unix executable permissions, resource manifest and all 224 audio hashes. Each
published attachment was downloaded again and SHA-256 verified. The public latest
endpoint selects v0.2.1, and its release body exactly matches the approved wording.
Local private validation/upload records remain under .local/releases/v0.2.1/.
No source or private build provenance was uploaded to the public release. Native
Linux/macOS desktop/GPU validation remains outstanding, as stated in the notes.
