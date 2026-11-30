#!/usr/bin/env python3
"""Archive boundaries, executable modes, checksums and release completeness."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
import zipfile


def module(name):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + ".py"))
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


packaging = module("package-release")
collector = module("collect-release")


class PackagingTests(unittest.TestCase):
    def test_audio_bundle_is_audited_and_preserved_in_both_archives(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary)
            source=root/"resources.zip"
            with zipfile.ZipFile(source,"w") as archive:
                archive.writestr("resources/newsound/random/click.ogg",b"OggS-click")
                archive.writestr("resources/music/calm1.ogg",b"OggS-music")
                archive.writestr("resources/pe/unused.png",b"not shipped")
            stage=root/"stage";stage.mkdir()
            spec={"sha256":packaging.sha256(source),"audio_files":2,"audio_bytes":20}
            resources=packaging.stage_audio(source,stage,spec)
            self.assertEqual(len(resources),2)
            binary=stage/"oxide-client";binary.write_bytes(b"fixture executable")
            readme=stage/"README.txt";readme.write_text("readme")
            hashes={name:packaging.sha256(path) for name,path in resources.items()}
            for extension in [".zip",".tar.gz"]:
                archive=root/("package"+extension)
                packaging.create_archive(binary,readme,archive,resources)
                packaging.verify_archive(archive,binary.name,packaging.sha256(binary),hashes)
            spec["sha256"]="wrong"
            with self.assertRaises(ValueError):
                packaging.stage_audio(source,stage,spec)

    def test_audio_archive_traversal_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            root=Path(temporary);source=root/"resources.zip"
            with zipfile.ZipFile(source,"w") as archive:
                archive.writestr("resources/newsound/../../escape.ogg",b"OggS")
            with self.assertRaises(ValueError):
                packaging.stage_audio(source,root/"stage",{"sha256":packaging.sha256(source)})
            self.assertFalse((root/"escape.ogg").exists())

    def test_archives_only_contain_binary_and_readme(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            readme = root / "README.txt"
            readme.write_text("readme")
            (root / "private-settings.json").write_text("must not ship")
            for name, extension in [("oxide-client.exe", ".zip"), ("oxide-client", ".tar.gz")]:
                binary = root / name
                binary.write_bytes(b"fixture executable")
                archive = root / ("package" + extension)
                packaging.create_archive(binary, readme, archive)
                packaging.verify_archive(archive, name, packaging.sha256(binary))
                with self.assertRaises(FileExistsError):
                    packaging.create_archive(binary, readme, archive)

    def make_platform_downloads(self, root, damaged_platform=None, damage=None):
        downloads = root / "downloads"
        spec = {"sha256": "fixture-source", "audio_files": 2, "audio_bytes": 12}
        for platform in packaging.TARGETS.values():
            folder = downloads / f"release-{platform}"
            folder.mkdir(parents=True)
            stage = root / platform
            stage.mkdir()
            binary = stage / ("oxide-client.exe" if platform.startswith("windows") else "oxide-client")
            binary.write_bytes(platform.encode())
            readme = stage / "README.txt"
            readme.write_text("readme")
            resources = {}
            for name, data in [("audio/resources/newsound/random/click.ogg", b"OggS-a"),
                               ("audio/resources/music/calm1.ogg", b"OggS-b")]:
                if platform == damaged_platform and damage == "different":
                    data = b"OggS-z"
                path = stage / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
                resources[name] = path
            manifest = stage / "RESOURCE_MANIFEST.json"
            manifest.write_text(json.dumps({
                "sourceArchiveSha256": spec["sha256"],
                "audioFiles": {name: packaging.sha256(path) for name, path in resources.items()},
                "embeddedTexturesSha256": "fixture-textures",
                "embeddedOxideLogoSha256": "fixture-logo",
            }))
            if platform == damaged_platform:
                name = next(iter(resources))
                if damage == "missing":
                    resources.pop(name)
                elif damage == "corrupt":
                    resources[name].write_bytes(b"OggS-z")
            resources[manifest.name] = manifest
            extension = ".zip" if platform.startswith("windows") else ".tar.gz"
            archive = folder / f"Oxide-v0.2.0-{platform}{extension}"
            packaging.create_archive(binary, readme, archive, resources)
            digest = packaging.sha256(archive)
            (folder / "SHA256SUMS.txt").write_text(f"{digest}  {archive.name}\n")
            (folder / "RELEASE_NOTES.md").write_text("same notes")
            (folder / "private.json").write_text("must not ship")
        return downloads, spec

    def test_complete_release_and_checksum_failure(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            downloads, spec = self.make_platform_downloads(root)
            destination = root / "attachments"
            result = collector.collect(downloads, destination, "0.2.0", spec)
            self.assertEqual(len(result), 4)
            self.assertEqual(len(list(destination.iterdir())), 6)
            self.assertFalse((destination / "private.json").exists())
            with self.assertRaises(ValueError):
                collector.collect(downloads, destination, "0.2.0", spec)
            result[0][0].write_bytes(b"corrupted")
            with self.assertRaises(ValueError):
                collector.collect(downloads, root / "bad-output", "0.2.0", spec)
            self.assertFalse((root / "bad-output").exists())

    def test_linux_and_both_mac_packages_cannot_omit_or_corrupt_audio(self):
        for platform in ["linux-x86_64", "macos-x86_64", "macos-aarch64"]:
            for damage in ["missing", "corrupt", "different"]:
                with self.subTest(platform=platform, damage=damage), tempfile.TemporaryDirectory() as temporary:
                    root = Path(temporary)
                    downloads, spec = self.make_platform_downloads(root, platform, damage)
                    destination = root / "attachments"
                    with self.assertRaises(ValueError):
                        collector.collect(downloads, destination, "0.2.0", spec)
                    self.assertFalse(destination.exists())

    def test_release_notes_ignore_platform_line_endings_but_not_different_wording(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            downloads, spec = self.make_platform_downloads(root)
            for platform in packaging.TARGETS.values():
                notes = b"Release\r\n\r\nBundled audio\r\n" if platform.startswith("windows") else b"Release\n\nBundled audio\n"
                (downloads / f"release-{platform}" / "RELEASE_NOTES.md").write_bytes(notes)
            collector.collect(downloads, root / "attachments", "0.2.0", spec)
            self.assertEqual((root / "attachments/RELEASE_NOTES.md").read_bytes(), b"Release\n\nBundled audio\n")
            (downloads / "release-macos-x86_64/RELEASE_NOTES.md").write_text("Different release")
            with self.assertRaises(ValueError):
                collector.collect(downloads, root / "mismatched-notes", "0.2.0", spec)


if __name__ == "__main__":
    unittest.main()
