#!/usr/bin/env python3
"""check-gate-features.py --members | --selftest

Holds every workspace member's own test build to the one feature set (Ev,
2026-12-06: "it's fine to have all of those on, i think? nightly could maybe
catch it if something would break because of that?"). Whatever a workspace
library is built on resolves, under `-p <member>`, as `--workspace` resolves
it. Then cargo builds one copy of each library, and every scope the gate,
closure.yml and a person build shares it (crates/dev-externals/Cargo.toml says
how the manifests arrange that).

It reads `cargo tree`, a resolve with no compile. A red names the features to
add and the manifest that takes them. It is red, too, when a member is missing
from its own parse, so a change in `cargo tree`'s output cannot pass as
agreement. ci.yml's lint job runs it.
"""
import concurrent.futures
import json
import re
import subprocess
import sys

# Members only a test build uses: no library is built on them.
TEST_ONLY = {"dev-externals", "source-scope", "speed-reference", "test-utils"}

def tree(scope: list[str], edges: str = "normal,dev,build") -> str:
    return subprocess.run(
        ["cargo", "tree", *scope, "-e", edges, "--prefix", "none", "-f", "{p} [{f}]"],
        check=True, capture_output=True, text=True,
    ).stdout


# `name vX.Y.Z` of any package, with its features; a path package has its path
# between them, and a proc macro says so. `(*)` marks a repeat and is dropped.
ANY_LINE = re.compile(r"^(\S+ v\S+)(?: \([^)]*\))* \[([^\]]*)\]")


def packages_features(tree_text: str) -> dict[str, set[str]]:
    """Each package in a `cargo tree --prefix none -f '{p} [{f}]'` listing,
    keyed by name and version, with every feature string it was printed with
    (a package built for the host and the target can print two)."""
    out: dict[str, set[str]] = {}
    for line in tree_text.splitlines():
        m = ANY_LINE.match(line.replace(" (*)", ""))
        if m:
            out.setdefault(m.group(1), set()).add(m.group(2))
    return out


def member_drift(
    member: str, got: dict[str, set[str]], workspace: dict[str, set[str]], shared: set[str]
) -> list[str]:
    """What `member`'s test build resolves differently from `--workspace`,
    over the `shared` packages (what the libraries in its graph are built
    on). A package built for a proc macro and for the target has two sets,
    and each must be one of `--workspace`'s."""
    out = []
    for name in sorted(shared & got.keys()):
        for features in sorted(got[name] - workspace.get(name, set())):
            have = set(features.split(","))
            closest = min(sorted(workspace.get(name, {""})), key=lambda w: len(set(w.split(",")) ^ have))
            missing = ", ".join(sorted(set(closest.split(",")) - have)) or "none missing, one too many"
            home = (
                f"crates/{member}/Cargo.toml's [dev-dependencies]" if name.endswith(" v0.0.0")
                else f"crates/dev-externals/Cargo.toml (a dev-dependency of {member})"
            )
            out.append(f"-p {member} builds {name} apart from --workspace; add to {home}: {missing}")
    return out


def check_members() -> int:
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        check=True, capture_output=True, text=True,
    ).stdout)
    members = sorted({p["name"] for p in meta["packages"]} - TEST_ONLY)
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        workspace = packages_features(tree(["--workspace"]))
        tests = dict(zip(members, pool.map(lambda m: packages_features(tree(["-p", m])), members), strict=True))
        builds = dict(zip(members, pool.map(lambda m: set(packages_features(tree(["-p", m], "normal,build"))), members), strict=True))
    unread = [m for m in members if f"{m} v0.0.0" not in tests[m].keys() & builds[m] & workspace.keys()]
    bad = [f"{m} is absent from its own cargo tree parse" for m in unread]
    for m in members:
        shared = set().union(*(builds[lib] for lib in members if f"{lib} v0.0.0" in tests[m]))
        bad += member_drift(m, tests[m], workspace, shared)
    for b in bad:
        print(f"::error::check-gate-features: {b}")
    if not bad:
        print(f"check-gate-features: each of {len(members)} `-p` scopes builds the libraries under it as --workspace does")
    return 1 if bad else 0


def selftest() -> None:
    whole = packages_features(
        "topo v0.0.0 (/r/crates/topo) [sweep-testing,test-support]\n"
        "scalar-map-derive v0.0.0 (proc-macro) (/r/crates/scalar-map-derive) []\n"
        "syn v2.0.119 [derive,extra-traits]\nsyn v2.0.119 [derive,visit]\nrand v0.9.5 [std]\n"
    )
    if packages_features("topo v0.0.0 (/r/crates/topo) [a] (*)\n") != {"topo v0.0.0": {"a"}}:
        raise SystemExit("check-gate-features selftest FAILED: a repeated package was misread")
    shared = {"topo v0.0.0", "syn v2.0.119", "scalar-map-derive v0.0.0"}
    if not shared <= whole.keys():
        raise SystemExit(f"check-gate-features selftest FAILED: package parse: {whole}")
    one_of_two = packages_features("syn v2.0.119 [derive,visit]\nrand v0.9.5 []\n")
    if member_drift("mesh", one_of_two, whole, shared):
        raise SystemExit("check-gate-features selftest FAILED: a set --workspace has, or an unshared package, was flagged")
    drift = member_drift(
        "mesh", packages_features("topo v0.0.0 (/r/crates/topo) [test-support]\nsyn v2.0.119 [derive]\n"), whole, shared
    )
    if len(drift) != 2 or "extra-traits" not in drift[0] or "crates/mesh/Cargo.toml" not in drift[1]:
        raise SystemExit(f"check-gate-features selftest FAILED: a drifted member read {drift}")
    print("check-gate-features selftest OK")


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        selftest()
        return 0
    if argv == ["--members"]:
        return check_members()
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
