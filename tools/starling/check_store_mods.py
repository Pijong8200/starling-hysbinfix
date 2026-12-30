#!/usr/bin/env python3
"""Checks that the mod store's libraries open in an APK built here.

A store library links to the game's Rust libraries by symbol name, and the names change with the
Cargo profile: an APK built with another one than the store's opens none of them, with no error on
screen (the Mods page stays on "Next start"). Usage: check_store_mods.py APK BUILD_ID LLVM_NM
"""
import json
import pathlib
import subprocess
import sys
import tempfile
import urllib.request
import zipfile

SAMPLES = 5


def symbols(nm, which, path):
    out = subprocess.check_output([nm, "-D", which, "--format=just-symbols", str(path)], text=True)
    return {name.split("@")[0] for name in out.split()}


def main():
    apk, build, nm = sys.argv[1:]
    base = f"https://github.com/starling-client/mod-builds/releases/download/mods-{build}/"
    with urllib.request.urlopen(base + "index.json") as response:
        mods = [m for m in json.load(response)["mods"] if m.get("abi") == "arm64-v8a"][:SAMPLES]
    if not mods:
        sys.exit(f"The mod store lists no arm64 library for game build {build}.")
    with tempfile.TemporaryDirectory() as temporary:
        folder = pathlib.Path(temporary)
        with zipfile.ZipFile(apk) as archive:
            archive.extractall(folder, [n for n in archive.namelist() if n.startswith("lib/arm64-v8a/")])
        defined = set()
        for library in (folder / "lib" / "arm64-v8a").glob("*.so"):
            defined |= symbols(nm, "--defined-only", library)
        failed = False
        for mod in mods:
            path = folder / "mod.so"
            urllib.request.urlretrieve(base + mod["file"], path)
            needed = {s for s in symbols(nm, "--undefined-only", path) if s.startswith("_R")}
            missing = needed - defined
            print(f"{mod['id']}: {len(needed)} game symbols needed, {len(missing)} missing")
            failed |= bool(missing) or not needed
    if failed:
        sys.exit("This APK can't open the store's mods: build with the fast profile and the store's game build.")


if __name__ == "__main__":
    main()
