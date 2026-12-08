"""Package local EXE, Android APK and complete source without network requests."""
from __future__ import annotations
import argparse
import json
import pathlib
import shutil
import subprocess
import zipfile


def main() -> None:
    repository = pathlib.Path(__file__).resolve().parents[2]
    windows = repository / "windows"
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--executable", type=pathlib.Path, help="Local compiled Windows EXE")
    parser.add_argument("--android-apk", type=pathlib.Path, help="Local Android release APK")
    arguments = parser.parse_args()
    manifest = json.loads((windows / "release.json").read_text(encoding="utf-8"))
    version = manifest["version"]
    output = repository / "release-output"
    output.mkdir(exist_ok=True)
    executable = output / f"XiaomiInterconnectToolkit-{version}-windows-x64.exe"
    executable_source = arguments.executable or windows / "target/release/MiPCM_GUI.exe"
    if executable_source.resolve() != executable.resolve():
        shutil.copy2(executable_source, executable)

    apk_name = "XiaomiDistFileUnlock-1.0.0.apk"
    apk = output / apk_name
    if arguments.android_apk:
        if arguments.android_apk.resolve() != apk.resolve():
            shutil.copy2(arguments.android_apk, apk)
    else:
        # Reuse this project's existing signed APK from the local Git object database.
        # CI checks out the full project history; no remote APK request is performed.
        source_commit = "4d9e996684f5d9ebdf4565891391392d7a97eb34"
        try:
            data = subprocess.check_output(
                ["git", "show", f"{source_commit}:releases/v1.0.0/{apk_name}"],
                cwd=repository,
                stderr=subprocess.PIPE,
            )
        except subprocess.CalledProcessError:
            parser.error("Local Git history has no Android APK; provide --android-apk <local-file>")
        apk.write_bytes(data)

    paths = subprocess.check_output(["git", "ls-files", "-z"], cwd=repository).split(b"\0")
    source_files = {path.decode("utf-8") for path in paths if path}
    archive = output / f"XiaomiInterconnectToolkit-{version}-source.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
        for relative in sorted(source_files):
            path = repository / relative
            if not path.is_file() or path.suffix.lower() in {".apk", ".jks", ".keystore", ".p12"}:
                continue
            if any(part in {".git", ".signing", "target", "build"} for part in pathlib.PurePosixPath(relative).parts):
                continue
            bundle.write(path, "XiaomiInterconnectToolkit/" + relative)

    (output / "SHA256SUMS.txt").unlink(missing_ok=True)
    shutil.copy2(windows / "RELEASE_NOTES.md", output / "RELEASE_NOTES.md")
    for path in [executable, apk, archive]:
        print(f"Packaged {path.name}")


if __name__ == "__main__":
    main()
