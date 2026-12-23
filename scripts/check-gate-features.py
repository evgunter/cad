#!/usr/bin/env python3
"""check-gate-features.py <cargo scope>... | --members | --selftest

Holds a gate build's scope to the feature set a `--workspace` build resolves
every workspace member with (crates/gate-features/Cargo.toml says why).

This check reads `cargo tree` (a resolve, no compile) for the scope given
and for `--workspace`, and goes red on any workspace member whose features
in the scope differ from its features in `--workspace`: ci-filter no longer
adding a pin crate, or a member growing a testing feature that some
dev-dependency turns on and neither `crates/gate-features/Cargo.toml` nor
`crates/gate-features-app/Cargo.toml` lists.
A bare `--workspace` scope passes by definition; a `--workspace --exclude …`
one is resolved and checked. It is red, too, when a `-p` package of the scope
is missing from the parse or the `--workspace` parse is empty, so a change in
`cargo tree`'s output cannot pass as agreement. closure.yml runs it on the
scope it is about to build. It holds the committed manifests, so ci.yml's test
and slow jobs run it from scripts/cut-self-dev-deps.py, which rewrites the
runner's manifests once it has passed; run after that, it would compare two
edited trees.

`--members` holds the rule for every `-p <member>` scope, and for the
external crates too: whatever a workspace library is built on resolves, in
each member's own test build, as `--workspace` resolves it. Then cargo builds
one copy of each library and every scope shares it
(crates/dev-externals/Cargo.toml says how the manifests arrange that). A red
names the features to add and the manifest that takes them.
"""
import concurrent.futures
import json
import re
import subprocess
import sys

# Members only a test build uses: no library is built on them.
TEST_ONLY = {"dev-externals", "gate-features", "gate-features-app", "source-scope", "speed-reference", "test-utils"}

# `name vX.Y.Z (/abs/path) [f1,f2]` for a path package, with `(proc-macro)`
# before the path for a proc macro; a registry package has no
# parenthesised path. `(*)` marks a repeat and is dropped.
LINE = re.compile(r"^(\S+) v\S+ (?:\(proc-macro\) )?\((/[^)]*)\) \[([^\]]*)\]")


def members_features(tree_text: str) -> dict[str, set[str]]:
    """Each path package in a `cargo tree --prefix none -f '{p} [{f}]'`
    listing, with every feature string it was printed with (a package built
    for the host and the target can print two)."""
    out: dict[str, set[str]] = {}
    for line in tree_text.splitlines():
        m = LINE.match(line.replace(" (*)", ""))
        if m:
            out.setdefault(m.group(1), set()).add(m.group(3))
    return out


def disagreements(scope: dict[str, set[str]], workspace: dict[str, set[str]]) -> list[str]:
    return [
        f"{name}: [{' | '.join(sorted(got))}] in the scope, [{' | '.join(sorted(workspace.get(name, set())))}] under --workspace"
        for name, got in sorted(scope.items())
        if got != workspace.get(name)
    ]


def unparsed(scope: list[str], got: dict[str, set[str]], workspace: dict[str, set[str]]) -> list[str]:
    """The scope's `-p` packages the parse did not see, and an empty
    `--workspace` parse: a listing the regex no longer reads."""
    named = [scope[i + 1] for i, a in enumerate(scope[:-1]) if a == "-p"]
    missing = [f"{p}: named by the scope, absent from its cargo tree parse" for p in named if p not in got]
    if not workspace:
        missing.append("the --workspace cargo tree parse is empty")
    return missing


def tree(scope: list[str], edges: str = "normal,dev,build") -> str:
    return subprocess.run(
        ["cargo", "tree", *scope, "-e", edges, "--prefix", "none", "-f", "{p} [{f}]"],
        check=True, capture_output=True, text=True,
    ).stdout


# `name vX.Y.Z` of any package, registry or path, with its features.
ANY_LINE = re.compile(r"^(\S+ v\S+)(?: \([^)]*\))* \[([^\]]*)\]")


def packages_features(tree_text: str) -> dict[str, set[str]]:
    """`members_features` over every package, keyed by name and version."""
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
    ws = members_features(
        "geom-core v0.0.0 (/r/crates/geom-core) [sym-revalue-testing,test-support]\n"
        "topo v0.0.0 (/r/crates/topo) [sweep-testing,test-support]\n"
        "syn v2.0.119 [derive,full]\n"
        "scalar-map-derive v0.0.0 (proc-macro) (/r/crates/scalar-map-derive) []\n"
    )
    if ws != {
        "geom-core": {"sym-revalue-testing,test-support"},
        "topo": {"sweep-testing,test-support"},
        "scalar-map-derive": {""},
    }:
        raise SystemExit(f"check-gate-features selftest FAILED: parse: {ws}")
    agree = members_features(
        "topo v0.0.0 (/r/crates/topo) [sweep-testing,test-support]\n"
        "geom-core v0.0.0 (/r/crates/geom-core) [sym-revalue-testing,test-support] (*)\n"
    )
    if disagreements(agree, ws):
        raise SystemExit("check-gate-features selftest FAILED: an agreeing scope was flagged")
    split = members_features("geom-core v0.0.0 (/r/crates/geom-core) [test-support]\n")
    if len(disagreements(split, ws)) != 1:
        raise SystemExit("check-gate-features selftest FAILED: a seed's narrower set was not flagged")
    if len(unparsed(["-p", "topo", "-p", "mesh"], {}, {})) != 3:
        raise SystemExit("check-gate-features selftest FAILED: an empty parse passed")
    if unparsed(["-p", "topo"], agree, ws):
        raise SystemExit("check-gate-features selftest FAILED: a full parse was flagged")
    whole = packages_features(
        "topo v0.0.0 (/r/crates/topo) [sweep-testing,test-support]\n"
        "scalar-map-derive v0.0.0 (proc-macro) (/r/crates/scalar-map-derive) []\n"
        "syn v2.0.119 [derive,extra-traits]\nsyn v2.0.119 [derive,visit]\nrand v0.9.5 [std]\n"
    )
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
    if not argv:
        print(__doc__, file=sys.stderr)
        return 2
    scope = " ".join(argv).split()
    if scope == ["--workspace"]:
        print("check-gate-features: a bare --workspace scope resolves the workspace set by definition")
        return 0
    got, workspace = members_features(tree(scope)), members_features(tree(["--workspace"]))
    bad = unparsed(scope, got, workspace) + disagreements(got, workspace)
    for b in bad:
        print(f"::error::check-gate-features: {b}")
    if bad:
        print(
            f"check-gate-features: `{' '.join(scope)}` does not resolve the workspace members with "
            "the --workspace feature set; see crates/gate-features/Cargo.toml",
            file=sys.stderr,
        )
        return 1
    print(f"check-gate-features: `{' '.join(scope)}` resolves every member as --workspace does")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
