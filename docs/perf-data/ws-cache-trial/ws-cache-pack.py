#!/usr/bin/env python3
"""ws-cache-pack.py — list the library units a build added to target/debug
since a marker file, for the workspace-crate cache.

usage: scripts/ws-cache-pack.py <marker> [--lower] > list   (paths relative to target/)

Every unit whose `.fingerprint/<name>-<hash>/` directory is newer than the
marker is listed with its outputs (`deps/*-<hash>*`, `build/<name>-<hash>/`),
EXCEPT a workspace member's test and bin units: their fingerprints read
`test-…`, `bin-…` or `example-…`, and the primer never links them, so
shipping one would ship a fingerprint for a binary that does not exist.
Registry crates are listed too: a gate build of one seed resolves some
registry crates with features the `--workspace` dependency cache
(build-default) does not hold, and a workspace library restored without
them reads "dependency changed" and rebuilds.
"""
import json
import os
import subprocess
import sys

LOWER = {"quantity", "geom-core", "geom", "bvh", "profile", "geom-brep", "topo"}
ROOT = "target/debug"


def members():
    md = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps"],
                                   check=True, capture_output=True, text=True).stdout)
    return {p["name"] for p in md["packages"]}


def main():
    marker = os.path.getmtime(sys.argv[1])
    lower = "--lower" in sys.argv
    ws = members()
    fp = os.path.join(ROOT, ".fingerprint")
    deps = os.listdir(os.path.join(ROOT, "deps"))
    build = set(os.listdir(os.path.join(ROOT, "build")))
    out = []
    for d in sorted(os.listdir(fp)):
        full = os.path.join(fp, d)
        if os.path.getmtime(full) <= marker:
            continue
        pkg, _, h = d.rpartition("-")
        files = os.listdir(full)
        if pkg in ws and any(f.startswith(("test-", "bin-", "example-")) for f in files):
            continue
        if lower and pkg in ws and pkg not in LOWER:
            continue
        out.append(f"debug/.fingerprint/{d}")
        out += [f"debug/deps/{f}" for f in deps if f.endswith(f"-{h}") or f"-{h}." in f]
        if d in build:
            out.append(f"debug/build/{d}")
    print("\n".join(out))


if __name__ == "__main__":
    main()
