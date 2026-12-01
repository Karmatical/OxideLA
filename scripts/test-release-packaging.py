#!/usr/bin/env python3
"""Archive boundaries, executable modes, checksums and release completeness."""
import importlib.util
from pathlib import Path
import tempfile
import tarfile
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

    def make_platform_downloads(self, root):
        downloads = root / "downloads"
        for platform in packaging.TARGETS.values():
            folder = downloads / f"release-{platform}"
            folder.mkdir(parents=True)
            stage = root / platform
            stage.mkdir()
            binary = stage / ("oxide-client.exe" if platform.startswith("windows") else "oxide-client")
            binary.write_bytes(platform.encode())
            readme = stage / "README.txt"
            readme.write_text("readme")
            extension = ".zip" if platform.startswith("windows") else ".tar.gz"
            archive = folder / f"Oxide-v0.2.0-{platform}{extension}"
            packaging.create_archive(binary, readme, archive)
            digest = packaging.sha256(archive)
            (folder / "SHA256SUMS.txt").write_text(f"{digest}  {archive.name}\n")
            (folder / "RELEASE_NOTES.md").write_text("same notes")
            (folder / "private.json").write_text("must not ship")
        return downloads

    def test_complete_release_and_checksum_failure(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            downloads = self.make_platform_downloads(root)
            destination = root / "attachments"
            result = collector.collect(downloads, destination, "0.2.0")
            self.assertEqual(len(result), 4)
            self.assertEqual(len(list(destination.iterdir())), 6)
            self.assertFalse((destination / "private.json").exists())
            with self.assertRaises(ValueError):
                collector.collect(downloads, destination, "0.2.0")
            result[0][0].write_bytes(b"corrupted")
            with self.assertRaises(ValueError):
                collector.collect(downloads, root / "bad-output", "0.2.0")
            self.assertFalse((root / "bad-output").exists())

    def test_package_without_executable_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            downloads = self.make_platform_downloads(root)
            folder = downloads / "release-linux-x86_64"
            archive = folder / "Oxide-v0.2.0-linux-x86_64.tar.gz"
            archive.unlink()
            readme = root / "README.txt"
            readme.write_text("readme")
            with tarfile.open(archive, "x:gz") as tar:
                tar.add(readme, arcname="README.txt")
            (folder / "SHA256SUMS.txt").write_text(f"{packaging.sha256(archive)}  {archive.name}\n")
            with self.assertRaises(ValueError):
                collector.collect(downloads, root / "attachments", "0.2.0")
            self.assertFalse((root / "attachments").exists())

    def test_release_notes_ignore_platform_line_endings_but_not_different_wording(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            downloads = self.make_platform_downloads(root)
            for platform in packaging.TARGETS.values():
                notes = b"Release\r\n\r\nNotes\r\n" if platform.startswith("windows") else b"Release\n\nNotes\n"
                (downloads / f"release-{platform}" / "RELEASE_NOTES.md").write_bytes(notes)
            collector.collect(downloads, root / "attachments", "0.2.0")
            self.assertEqual((root / "attachments/RELEASE_NOTES.md").read_bytes(), b"Release\n\nNotes\n")
            (downloads / "release-macos-x86_64/RELEASE_NOTES.md").write_text("Different release")
            with self.assertRaises(ValueError):
                collector.collect(downloads, root / "mismatched-notes", "0.2.0")


if __name__ == "__main__":
    unittest.main()
