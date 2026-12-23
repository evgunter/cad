#!/usr/bin/env python3
"""Drop, from this checkout, each member's dev-dependency on itself.

    python3 scripts/cut-self-dev-deps.py -p topo -p gate-features

Run by ci.yml's build jobs, on a runner's throwaway checkout, before they
build. It rewrites `crates/*/Cargo.toml` and never puts them back; cargo
drops the edges from `Cargo.lock` as it goes.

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
difference that is left is red.
"""
import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location("check_gate_features", ROOT / "scripts/check-gate-features.py")
assert _spec is not None and _spec.loader is not None
gate_features = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(gate_features)


def without_self_edge(name: str, manifest: str) -> str:
    """`manifest` less its one-line dependency on `name` itself."""
    return re.sub(rf'^{re.escape(name)} = \{{ path = "\."[^\n]*\}}\n', "", manifest, flags=re.M)


def selftest() -> None:
    edge = 'topo = { path = ".", features = ["sweep-testing", "test-support"] }\n'
    kept = '[dev-dependencies]\ntopo-kit = { path = "." }\ngeom = { path = "../geom" }\n# topo = { path = "." }\n'
    if without_self_edge("topo", kept + edge + "\n[[test]]\n") != kept + "\n[[test]]\n":
        raise SystemExit("cut-self-dev-deps selftest FAILED: the self edge alone was not cut")
    print("cut-self-dev-deps selftest OK")


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        selftest()
        return 0
    scope = " ".join(argv).split()
    if not scope:
        print(__doc__, file=sys.stderr)
        return 2

    def features() -> dict[str, set[str]]:
        return gate_features.members_features(gate_features.tree(scope))

    before = features()
    cut: dict[str, tuple[Path, str]] = {}
    for path in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        name, text = path.parent.name, path.read_text()
        if name in before and (new := without_self_edge(name, text)) != text:
            cut[name] = (path, text)
            path.write_text(new)
    after = features()
    for name in [n for n in cut if before.get(n) != after.get(n)]:
        path, text = cut.pop(name)
        path.write_text(text)
    if moved := {n for n, now in features().items() if now != before.get(n)}:
        print(f"::error::cut-self-dev-deps: {', '.join(sorted(moved))} would build with other features than before the cut")
        return 1
    print(f"cut-self-dev-deps: {', '.join(cut) or 'no member'}: built with the same features, without an edge to itself")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
