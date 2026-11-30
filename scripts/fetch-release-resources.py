#!/usr/bin/env python3
"""Fetch the audited resource input for native CI without checking game assets into Git."""
import json
import os
from pathlib import Path
import tempfile
import urllib.parse
import urllib.request
import hashlib


class ResourceRedirects(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, request, fp, code, message, headers, new_url):
        redirected = super().redirect_request(request, fp, code, message, headers, new_url)
        if redirected is not None:
            # GitHub returns a signed download URL; never forward the API credential.
            redirected.remove_header("Authorization")
        return redirected

root = Path(__file__).resolve().parent.parent
spec = json.loads((root / "data/release-resources.json").read_text(encoding="utf-8"))
destination = root / ".local/release-inputs/resources.zip"
if destination.is_file() and hashlib.sha256(destination.read_bytes()).hexdigest() == spec["sha256"]:
    print("Audited resource input already present.")
else:
    url = os.environ.get("OXIDE_RESOURCE_URL", "")
    if urllib.parse.urlparse(url).scheme != "https":
        raise SystemExit("Set OXIDE_RESOURCE_URL to an HTTPS URL for the audited resources.zip before running native release builds.")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary:
        downloaded = Path(temporary) / "resources.zip"
        headers = {"User-Agent": "Oxide-Release-Resources"}
        parsed = urllib.parse.urlparse(url)
        repository = os.environ.get("GITHUB_REPOSITORY", "")
        token = os.environ.get("GH_TOKEN")
        if token and repository and parsed.hostname == "api.github.com" and parsed.path.startswith(f"/repos/{repository}/releases/assets/"):
            headers.update({"Authorization": "Bearer " + token, "Accept": "application/octet-stream"})
        request = urllib.request.Request(url, headers=headers)
        opener = urllib.request.build_opener(ResourceRedirects())
        with opener.open(request, timeout=120) as response, downloaded.open("wb") as stream:
            if urllib.parse.urlparse(response.geturl()).scheme != "https":
                raise ValueError("Resource download redirected outside HTTPS")
            count = 0
            while chunk := response.read(1024 * 1024):
                count += len(chunk)
                if count > 512 * 1024 * 1024:
                    raise ValueError("Resource download exceeds the 512 MiB limit")
                stream.write(chunk)
        if hashlib.sha256(downloaded.read_bytes()).hexdigest() != spec["sha256"]:
            raise ValueError("Downloaded resources do not match the audited release input")
        downloaded.replace(destination)
    print("Fetched and verified the audited release resource input.")
