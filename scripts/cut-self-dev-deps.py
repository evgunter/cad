#!/usr/bin/env python3
"""Drop, from this checkout, each member's dev-dependency on itself.

    python3 scripts/cut-self-dev-deps.py -p topo -p gate-features

Run by ci.yml's build jobs, on a runner's throwaway checkout, before they
build. It rewrites `crates/*/Cargo.toml` and never puts them back, and cargo
drops the edges from `Cargo.lock` as it goes: IN A JOB THAT RUNS THIS, THE
MANIFESTS ARE NO LONGER THE COMMITTED ONES. So it runs
`check-gate-features.py` on the scope itself, first. After the cut that check
would compare two cut trees, and a testing feature that only its owner's
self edge names would be in neither.

WHY. A member names itself (`topo = { path = ".", features = [...] }`) so
that `cargo test -p topo` builds its `tests/` with its testing features on.
Cargo hands a dev-dependency to every test target alike, so the member's
unit-test harness, which is the crate compiled over again and names nothing
of the library's, may not start until that library has finished its codegen.
`topo`'s harness is the longest unit of a kernel build, and it waits for the
second longest. In a gate's scope the pin crates (`crates/gate-features` and
`gate-features-app`) turn the same features on, so the edge adds only the
wait.

WHAT KEEPS THE BUILD THE SAME. The features every member resolves with in the
scope are read from `cargo tree` before the cut and after it. A member whose
own edge was the only one to turn a feature on keeps its edge, and a
difference that is left is red. So are a listing with no member in it, and a
self edge in a form this script does not cut.
"""
import contextlib
import importlib.util
import re
import sys
import tempfile
import tomllib
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location("check_gate_features", ROOT / "scripts/check-gate-features.py")
assert _spec is not None and _spec.loader is not None
gate_features = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(gate_features)

Features = dict[str, set[str]]


class Refused(Exception):
    """The cut cannot be made, or changed the build."""


def without_self_edge(name: str, manifest: str) -> str:
    """`manifest` less its dependency on `name` itself."""
    cut = re.sub(rf'^{re.escape(name)} = \{{ path = "\."[^}}]*\}}\n', "", manifest, flags=re.M)
    if name in tomllib.loads(cut).get("dev-dependencies", {}):
        raise Refused(f"{name}'s dev-dependency on itself is not written `{name} = {{ path = \".\", ... }}`, the form this cuts")
    return cut


def cut_self_edges(root: Path, features: Callable[[], Features]) -> tuple[list[str], list[str]]:
    """Cuts the self edges under `root` that `features` does not need: the
    members cut, and the members whose edge was put back."""
    before = features()
    if not before:
        raise Refused("cargo tree's listing holds no workspace member this can read")
    edited: dict[str, tuple[Path, str]] = {}
    for path in sorted((root / "crates").glob("*/Cargo.toml")):
        name, text = path.parent.name, path.read_text()
        if name in before and (new := without_self_edge(name, text)) != text:
            edited[name] = (path, text)
            path.write_text(new)
    after = features()
    kept = [n for n in edited if before[n] != after.get(n)]
    for name in kept:
        path, text = edited.pop(name)
        path.write_text(text)
    now = features()
    if moved := sorted(n for n in before.keys() | now.keys() if before.get(n) != now.get(n)):
        raise Refused(f"{', '.join(moved)} would build with other features than before the cut")
    return list(edited), kept


def selftest() -> None:
    def expect(what: str, got: object, want: object) -> None:
        if got != want:
            raise SystemExit(f"cut-self-dev-deps selftest FAILED: {what}: {got}")

    def refusal(run: Callable[[], object]) -> str:
        try:
            return f"not refused: {run()}"
        except Refused as exc:
            return str(exc)

    edge = 'topo = { path = ".", features = ["a", "b"] }\n'
    lines = 'topo = { path = ".", features = [\n    "a",\n] }\n'
    rest = '[dev-dependencies]\ntopo-kit = { path = "." }\ngeom = { path = "../geom" }\n# topo = { path = "." }\n'
    for spelled in (edge, lines):
        expect("the self edge alone is cut", without_self_edge("topo", rest + spelled + "\n[lib]\n"), rest + "\n[lib]\n")
    table = '[dev-dependencies.topo]\npath = "."\n'
    expect("another spelling is refused", "is not written" in refusal(lambda: without_self_edge("topo", table)), True)

    # `pin` turns on the feature `pinned`'s self edge names; only the self
    # edge of `alone` turns on its own.
    def member(name: str, pins: str = "") -> str:
        return (
            f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2021"\n\n[features]\ntesting = []\n\n'
            f'[dev-dependencies]\n{pins}{name} = {{ path = ".", features = ["testing"] }}\n'
        )

    manifests = {
        "alone": member("alone"),
        "pin": member("pin", 'pinned = { path = "../pinned", features = ["testing"] }\n'),
        "pinned": member("pinned"),
    }
    with tempfile.TemporaryDirectory() as tmp, contextlib.chdir(tmp):
        root = Path(tmp)
        (root / "Cargo.toml").write_text('[workspace]\nresolver = "2"\nmembers = ["crates/*"]\n')

        def written() -> dict[str, str]:
            return {n: (root / f"crates/{n}/Cargo.toml").read_text() for n in manifests}

        def plant() -> None:
            for name, text in manifests.items():
                (root / f"crates/{name}/src").mkdir(parents=True, exist_ok=True)
                (root / f"crates/{name}/src/lib.rs").write_text("")
                (root / f"crates/{name}/Cargo.toml").write_text(text)

        def features() -> Features:
            return gate_features.members_features(gate_features.tree(["--workspace"]))

        plant()
        expect("a needed edge is kept, another cut", cut_self_edges(root, features), (["pinned"], ["alone", "pin"]))
        cut = manifests | {"pinned": without_self_edge("pinned", manifests["pinned"])}
        expect("only the edge named is gone from disk", written(), cut)

        # A member the cut did not edit, resolved otherwise after it.
        def moving() -> Features:
            return features() | {"other": {"testing" if written() == manifests else ""}}

        plant()
        expect("any other difference is refused", refusal(lambda: cut_self_edges(root, moving)),
               "other would build with other features than before the cut")
        plant()
        expect("an unreadable listing is refused", "no workspace member" in refusal(lambda: cut_self_edges(root, dict)), True)
        expect("and nothing is cut", written(), manifests)
    print("cut-self-dev-deps selftest OK")


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        selftest()
        return 0
    scope = " ".join(argv).split()
    if not scope:
        print(__doc__, file=sys.stderr)
        return 2
    if red := gate_features.main(scope):
        return red
    try:
        cut, kept = cut_self_edges(ROOT, lambda: gate_features.members_features(gate_features.tree(scope)))
    except Refused as exc:
        print(f"::error::cut-self-dev-deps: {exc}")
        return 1
    print(f"cut-self-dev-deps: dropped the edge to itself of: {', '.join(cut) or 'no member'}; every member resolves with the features it had")
    if kept:
        print(f"cut-self-dev-deps: left in place, since no other edge turns the features on: {', '.join(kept)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
