#!/usr/bin/env python3
"""check-gate-features.py <cargo scope>... | --selftest

Holds a seed-scoped gate build to the feature set a `--workspace` build
resolves every workspace member with (Ev, 2026-12-06: "it's fine to have all
of those on, i think? nightly could maybe catch it if something would break
because of that?").

Cargo unifies features over the packages a build selects, dev-dependencies
included, so `cargo test -p mesh -p test-utils` used to compile geom-core,
bvh, topo ... with only the testing features mesh's own dev-dependencies
named: a different unit per seed, none of them the unit the nightly and
TIER=all build. scripts/ci-filter.py appends `-p gate-features` to every
`-p` scope the gate and closure.yml build (`with_gate_features`), and that
crate's dev-dependencies name the lower crates' testing features.

This check reads `cargo tree` (a resolve, no compile) for each scope given
and for `--workspace`, and goes red on any workspace member whose features
in the scope differ from its features in `--workspace`. That covers both
ways the guarantee can rot: ci-filter stops adding the crate, or a lower
crate grows a testing feature that some member's dev-dependency turns on
and `crates/gate-features/Cargo.toml` does not list. A `--workspace` scope
passes trivially. ci.yml's test job and closure.yml run it on the scope
they are about to build.
"""
import re
import subprocess
import sys

# `name vX.Y.Z (/abs/path) [f1,f2]` for a path package; a registry package
# has no parenthesised path. `(*)` marks a repeat and is dropped.
LINE = re.compile(r"^(\S+) v\S+ \((/[^)]*)\) \[([^\]]*)\]")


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


def tree(scope: list[str]) -> str:
    return subprocess.run(
        ["cargo", "tree", *scope, "-e", "normal,dev,build", "--prefix", "none", "-f", "{p} [{f}]"],
        check=True, capture_output=True, text=True,
    ).stdout


def selftest() -> None:
    ws = members_features(
        "geom-core v0.0.0 (/r/crates/geom-core) [sym-revalue-testing,test-support]\n"
        "topo v0.0.0 (/r/crates/topo) [sweep-testing,test-support]\n"
        "syn v2.0.119 [derive,full]\n"
    )
    if ws != {"geom-core": {"sym-revalue-testing,test-support"}, "topo": {"sweep-testing,test-support"}}:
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
    print("check-gate-features selftest OK")


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        selftest()
        return 0
    if not argv:
        print(__doc__, file=sys.stderr)
        return 2
    scope = " ".join(argv).split()
    if scope == ["--workspace"] or "--workspace" in scope:
        print("check-gate-features: a --workspace scope resolves the workspace set by definition")
        return 0
    bad = disagreements(members_features(tree(scope)), members_features(tree(["--workspace"])))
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
