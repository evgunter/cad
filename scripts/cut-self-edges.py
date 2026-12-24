#!/usr/bin/env python3
"""cut-self-edges.py [<root>] | --selftest

Lets a crate's unit-test harness compile beside the crate's own library in a
CI job, by editing the job's checkout. NEVER RUN IT IN A TREE YOU WORK IN: it
rewrites crates/*/Cargo.toml, and nothing puts them back.

A crate turns its testing features on for `tests/` through a dev-dependency on
itself (scripts/gates/test-support-self-edge.sh requires it). Cargo hands a
dev-dependency to every test target, so the unit-test harness, which is the
crate compiled over again and links nothing of the library, waits for the
library's codegen all the same. Cargo has no dev-dependency for one target.

This takes each such edge out and puts the features it names in the crate's
`default`. A package named by `-p` or `--workspace` builds with its default
features, so every later cargo command in the job resolves the features it did
before, with no flag to pass. A member that is only a dependency gets them too,
as it does without this from its consumers' test edges
(scripts/check-gate-features.py --members holds that).

Run it after rust-cache, which hashes the manifests into its key. It is red
when it finds no edge to cut, and when a self edge is spelled some way it does
not read, so it cannot stop working in silence.
"""
import contextlib
import io
import re
import sys
import tempfile
import tomllib
from pathlib import Path

DEFAULT = re.compile(r"^default = \[(.*)\]$", re.M)


def cut(text: str) -> tuple[str, list[str]]:
    """The manifest without its self edge, and the features the edge named."""
    before = tomllib.loads(text)
    name = before["package"]["name"]
    if name not in before.get("dev-dependencies", {}):
        return text, []
    edge = re.compile(rf'^{re.escape(name)} = \{{ path = "\.", features = \[([^\]\n]*)\] \}}\n', re.M)
    out, edges = edge.subn("", text)
    if edges != 1:
        raise ValueError(f'{name}\'s dev-dependency on itself is not one line of `{name} = {{ path = ".", features = [..] }}`')
    named = before["dev-dependencies"][name]["features"]
    default = before.get("features", {}).get("default", [])
    listed = ", ".join(f'"{f}"' for f in [*default, *named])
    line = f"default = [{listed}]"
    if "default" in before.get("features", {}):
        out, headers = DEFAULT.subn(line, out)
    else:
        out, headers = re.subn(r"^\[features\]$", f"[features]\n{line}", out, flags=re.M)
    # What was meant, and nothing else, is what changed.
    before["dev-dependencies"].pop(name)
    before.setdefault("features", {})["default"] = [*default, *named]
    if headers != 1 or tomllib.loads(out) != before:
        raise ValueError(f"{name}'s [features] table is not one this can add a default to")
    return out, named


def run(root: Path) -> int:
    done = []
    for manifest in sorted(root.glob("crates/*/Cargo.toml")):
        try:
            text, named = cut(manifest.read_text())
        except ValueError as e:
            print(f"::error::cut-self-edges: {manifest}: {e}")
            return 1
        if named:
            manifest.write_text(text)
            done.append(f"{manifest.parent.name} ({', '.join(named)})")
    if not done:
        print(f"::error::cut-self-edges: no crate under {root}/crates names itself as a dev-dependency")
        return 1
    print(f"cut-self-edges: {len(done)} crates' test features are defaults in this checkout: {'; '.join(done)}")
    return 0


def selftest() -> int:
    head = '[package]\nname = "a"\n'
    edge = '[dev-dependencies]\nb = { path = "../b" }\na = { path = ".", features = ["t", "u"] }\n'
    plain, named = cut(head + "[features]\nt = []\nu = []\n" + edge)
    assert named == ["t", "u"], named
    assert tomllib.loads(plain)["features"]["default"] == ["t", "u"], plain
    assert list(tomllib.loads(plain)["dev-dependencies"]) == ["b"], plain
    kept, _ = cut(head + '[features]\ndefault = ["d"]\nd = []\nt = []\nu = []\n' + edge)
    assert tomllib.loads(kept)["features"]["default"] == ["d", "t", "u"], kept
    none = head + '[dev-dependencies]\nb = { path = "../b" }\n'
    assert cut(none) == (none, [])
    for bad in (
        head + edge,  # no [features] table
        head + '[features]\nt = []\n[dev-dependencies]\na = { features = ["t"], path = "." }\n',
        head + '[features]\ndefault = [\n  "t",\n]\nt = []\nu = []\n' + edge,
    ):
        try:
            cut(bad)
        except ValueError:
            continue
        raise AssertionError(f"read a manifest it cannot: {bad}")
    with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(io.StringIO()):
        assert run(Path(tmp)) == 1, "nothing to cut is red"
    print("cut-self-edges selftest OK")
    return 0


if __name__ == "__main__":
    args = sys.argv[1:]
    if args == ["--selftest"]:
        sys.exit(selftest())
    if len(args) > 1 or any(a.startswith("-") for a in args):
        sys.exit(__doc__)
    sys.exit(run(Path(args[0] if args else ".")))
