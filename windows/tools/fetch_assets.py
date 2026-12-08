"""Verify local build assets first; fetch only missing or mismatched upstream assets."""
from __future__ import annotations
import hashlib
import json
import pathlib
import urllib.request


def main() -> None:
    root = pathlib.Path(__file__).resolve().parents[1]
    assets = json.loads((root / "third-party-assets.json").read_text(encoding="utf-8"))
    for asset in assets:
        path = (root / asset["path"]).resolve()
        if not path.is_relative_to(root):
            raise ValueError("Asset path escapes the Windows project")
        if path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == asset["sha256"]:
            print(f"Verified {asset['path']}")
            continue
        request = urllib.request.Request(asset["url"], headers={"User-Agent": "XiaomiInterconnectToolkit-build"})
        with urllib.request.urlopen(request, timeout=90) as response:
            data = response.read(32 * 1024 * 1024 + 1)
        if len(data) > 32 * 1024 * 1024 or hashlib.sha256(data).hexdigest() != asset["sha256"]:
            raise ValueError(f"Asset digest mismatch: {asset['path']}")
        path.parent.mkdir(parents=True, exist_ok=True)
        temporary = path.with_name(path.name + ".download.tmp")
        temporary.write_bytes(data)
        temporary.replace(path)
        print(f"Fetched and verified {asset['path']} ({len(data)} bytes)")


if __name__ == "__main__":
    main()
