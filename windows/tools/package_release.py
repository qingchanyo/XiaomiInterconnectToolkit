"""Package the EXE, unchanged Android APK, checksums and complete source."""
from __future__ import annotations
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import urllib.request
import zipfile


def main() -> None:
    repository = pathlib.Path(__file__).resolve().parents[2]
    windows = repository / "windows"
    manifest = json.loads((windows / "release.json").read_text(encoding="utf-8"))
    version = manifest["version"]
    output = repository / "release-output"
    output.mkdir(exist_ok=True)
    executable = output / f"XiaomiInterconnectToolkit-{version}-windows-x64.exe"
    shutil.copy2(windows / "target/release/MiPCM_GUI.exe", executable)

    apk_name = "XiaomiDistFileUnlock-1.0.0.apk"
    apk = output / apk_name
    github_repo = os.environ.get("GITHUB_REPOSITORY", "qingchanyo/XiaomiDistFileUnlock")
    source_commit = "4d9e996684f5d9ebdf4565891391392d7a97eb34"
    url = f"https://raw.githubusercontent.com/{github_repo}/{source_commit}/releases/v1.0.0/{apk_name}"
    with urllib.request.urlopen(url, timeout=90) as response:
        data = response.read(2 * 1024 * 1024)
    expected = "3d6d8f153b821c3c1a74be626509ee6fa6ab5be1cef8b17d7cf1d3d33021abe2"
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError("Existing Android release APK checksum mismatch")
    apk.write_bytes(data)

    paths = subprocess.check_output(["git", "ls-files", "-z"], cwd=repository).split(b"\0")
    source_files = {path.decode("utf-8") for path in paths if path}
    for asset in json.loads((windows / "third-party-assets.json").read_text(encoding="utf-8")):
        source_files.add("windows/" + asset["path"])
    archive = output / f"XiaomiInterconnectToolkit-{version}-source.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
        for relative in sorted(source_files):
            path = repository / relative
            if not path.is_file() or path.suffix.lower() in {".apk", ".jks", ".keystore", ".p12"}:
                continue
            if any(part in {".git", ".signing", "target", "build"} for part in pathlib.PurePosixPath(relative).parts):
                continue
            bundle.write(path, "XiaomiInterconnectToolkit/" + relative)

    checksums = []
    for path in [executable, apk, archive]:
        checksums.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}")
    (output / "SHA256SUMS.txt").write_text("\n".join(checksums) + "\n", encoding="utf-8")
    shutil.copy2(windows / "RELEASE_NOTES.md", output / "RELEASE_NOTES.md")
    print("\n".join(checksums))


if __name__ == "__main__":
    main()
