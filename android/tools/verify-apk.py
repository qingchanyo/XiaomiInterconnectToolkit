#!/usr/bin/env python3
"""Verify the actual APK's module resources and DEX boundary, using only stdlib.

Signature verification is separate: use Android SDK apksigner verify.
"""

import argparse
import struct
import zipfile
from collections import Counter

ENTRY = "io.github.qingchanyo.xiaomidistfileunlock.FileUnlockModule"
PREFIX = "META-INF/xposed/"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def dex_classes(data):
    require(data[:4] == b"dex\n" and len(data) >= 112, "Invalid DEX header")

    def uint(offset):
        return struct.unpack_from("<I", data, offset)[0]

    strings = []
    for index in range(uint(56)):
        offset = uint(uint(60) + index * 4)
        while data[offset] & 0x80:  # Skip the ULEB128 UTF-16 length.
            offset += 1
        offset += 1
        end = data.index(b"\0", offset)
        strings.append(data[offset:end].decode("utf-8", errors="replace"))
    types = [strings[uint(uint(68) + index * 4)] for index in range(uint(64))]
    for index in range(uint(96)):
        offset = uint(100) + index * 32
        superclass = uint(offset + 8)
        yield types[uint(offset)], None if superclass == 0xFFFFFFFF else types[superclass]


def verify(path):
    with zipfile.ZipFile(path) as apk:
        names = apk.namelist()
        require(all(count == 1 for count in Counter(names).values()), "Duplicate ZIP entries")
        require("AndroidManifest.xml" in names, "Missing Android manifest")
        require("assets/xposed_init" not in names, "Legacy Xposed entry must not be present")
        require(not any(name.endswith(".so") for name in names), "Unexpected native library")

        def text(name):
            return apk.read(PREFIX + name).decode("utf-8").strip()

        require(text("java_init.list") == ENTRY, "Incorrect Modern Xposed entry")
        require(text("scope.list") == "com.milink.service", "Scope must contain only MiLink")
        props = {}
        for line in text("module.prop").splitlines():
            key, separator, value = line.partition("=")
            require(separator and key not in props, "Invalid or duplicate module property")
            props[key] = value
        require(props == {
            "minApiVersion": "102", "targetApiVersion": "102",
            "staticScope": "true", "autoHotReload": "false",
        }, "Unexpected API version or module properties")

        classes = {}
        for name in names:
            if name.startswith("classes") and name.endswith(".dex"):
                for descriptor, superclass in dex_classes(apk.read(name)):
                    require(descriptor not in classes, "Duplicate DEX class")
                    classes[descriptor] = superclass
        require(classes, "Missing DEX code")
        require(classes.get("L" + ENTRY.replace(".", "/") + ";") ==
                "Lio/github/libxposed/api/XposedModule;", "Incorrect module superclass")
        require(not any(name.startswith("Lio/github/libxposed/api/") for name in classes),
                "Framework API has been bundled into the module")
        require(not any(name.startswith("Lde/robv/android/xposed/") for name in classes),
                "Legacy Xposed API found in the module")
        require(not any(name.startswith("Lcom/xiaomi/") for name in classes),
                "Test fixture or Xiaomi implementation accidentally packaged")
        require(not any(name.startswith("Lorg/junit/") for name in classes),
                "Test dependency accidentally packaged")
    print(f"APK structure verified: Modern API 102, exact MiLink scope, {len(classes)} DEX classes.")
    print("No bundled framework API, Xiaomi fixtures, native libraries or legacy entry.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("apk")
    verify(parser.parse_args().apk)
