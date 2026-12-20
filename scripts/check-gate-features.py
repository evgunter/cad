#!/usr/bin/env python3
"""check-gate-features.py <cargo scope>... | --selftest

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
`cargo tree`'s output cannot pass as agreement. ci.yml's test job and
closure.yml run it on the scope they are about to build.
"""
import re
import subprocess
import sys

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
    print("check-gate-features selftest OK")


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        selftest()
        return 0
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
