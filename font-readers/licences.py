#!/usr/bin/env python3
"""The licence notices of what a font reader is built from.

    font-readers/licences.py DIR    those of font-readers/DIR, to stdout

A reader's file holds the compiled code of the crates listed, so it carries
their notices, and those of Rust's standard library.
"""

import json
import pathlib
import subprocess
import sys

NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")
TARGET = "wasm32-unknown-unknown"


def main() -> None:
    here = pathlib.Path(__file__).resolve().parent / sys.argv[1]
    graph = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--locked", "--format-version=1", f"--filter-platform={TARGET}"],
            cwd=here,
            check=True,
            capture_output=True,
            text=True,
        ).stdout
    )
    packages = {package["id"]: package for package in graph["packages"]}
    nodes = {node["id"]: node for node in graph["resolve"]["nodes"]}

    def compiled(package: dict) -> bool:
        return all(target["kind"] != ["proc-macro"] for target in package["targets"])

    # What a proc macro is built from stays in the compiler.
    root = graph["resolve"]["root"]
    seen, waiting = {root}, [root]
    while waiting:
        for dep in nodes[waiting.pop()]["deps"]:
            normal = any(kind["kind"] is None for kind in dep["dep_kinds"])
            if normal and dep["pkg"] not in seen and compiled(packages[dep["pkg"]]):
                seen.add(dep["pkg"])
                waiting.append(dep["pkg"])

    texts: dict[str, list[str]] = {}
    print("Licence notices for the font reader beside this file.\n")
    print("It is built from the crates below and from Rust's standard library, whose")
    print("licence is MIT OR Apache-2.0 (Copyright (c) The Rust Project Contributors).")
    print("That library holds the crates dlmalloc and hashbrown, which are under the")
    print("same two licences, and compiler_builtins, which is under MIT and the")
    print("Apache-2.0 licence with the LLVM exception.\n")
    for package in sorted((packages[key] for key in seen - {root}), key=lambda p: p["name"]):
        name = f"{package['name']} {package['version']}"
        print(f"  {name}: {package['license']}")
        folder = pathlib.Path(package["manifest_path"]).parent
        found = [file for file in sorted(folder.iterdir()) if file.name.upper().startswith(NAMES)]
        if not found:
            print("    (its package holds no licence file; its authors: " + ", ".join(package["authors"]) + ")")
        for file in found:
            text = "\n".join(line.rstrip() for line in file.read_text(encoding="utf-8").splitlines()).strip()
            texts.setdefault(text, []).append(f"{name}, {file.name}")
    for text, owners in texts.items():
        print("\n" + "=" * 72)
        print("\n".join(owners))
        print("-" * 72 + "\n")
        print(text)


main()
