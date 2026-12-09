#!/usr/bin/env python3
"""check-mono-anchors.py <target-dir> <marker> | --selftest

Holds `crates/verbs/src/mono_anchors.rs` to its job: under shared generics
(opt-level 0/1, the gate's build), the anchored verb doors editor-core calls are
code-generated in verbs and linked from there, so editor-core's library
defines none of them. One of the four anchored doors (`DOOR`) instantiated
at a scalar the anchors do not list is code-generated in editor-core again,
with its whole callee tree; this check goes red, names every such symbol,
and the repair is to anchor that scalar in verbs. A verb door outside the
four is not read.

It reads the defined text symbols (`nm -C`, Rust v0 demangling) of every
`libeditor_core-*.rlib` under `<target-dir>/debug/deps` written after the
file `<marker>`, and passes, saying so, when the build wrote none: a scope
that does not reach editor-core, or a target directory that kept it fresh
(CI's restored cache holds no workspace member, so there it is the former).
It is red when no `libverbs-*.rlib` defines an anchored door, so a build
that never shared generics, or an `nm` that cannot demangle, cannot pass
as clean. ci.yml's test job and closure.yml run it after their builds.
"""
import glob
import os
import re
import subprocess
import sys

# The anchored doors, demangled: `<verbs::verb::Boolean>::run_pair::<…>`,
# `<verbs::verb::Blend<f64>>::run`, and so on.
DOOR = re.compile(
    r"<verbs::verb::(?:Boolean>::run_pair|(?:Blend<.*>>::run|Split<.*>>::run_split"
    r"|Extrude<.*>>::run_profile))(?:::<|$)"
)


def doors(symbols: str) -> list[str]:
    """The anchored-door instances among `nm -C --defined-only` lines
    (`addr type name`), text symbols only."""
    out = []
    for line in symbols.splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[1] in "TtWw" and DOOR.search(parts[2]):
            out.append(parts[2])
    return sorted(set(out))


def defined(rlib: str) -> str:
    r = subprocess.run(
        ["nm", "-C", "--defined-only", rlib], capture_output=True, text=True, check=False
    )
    return r.stdout


def main(target: str, marker: str) -> int:
    deps = os.path.join(target, "debug", "deps")
    since = os.path.getmtime(marker)
    editor = [
        r for r in sorted(glob.glob(os.path.join(deps, "libeditor_core-*.rlib")))
        if os.path.getmtime(r) > since
    ]
    verbs = sorted(glob.glob(os.path.join(deps, "libverbs-*.rlib")))
    if not editor:
        print("check-mono-anchors: this build wrote no editor-core library; nothing to check")
        return 0
    anchored = max((len(doors(defined(v))) for v in verbs), default=0)
    if not anchored:
        print(
            "check-mono-anchors: no verbs rlib defines an anchored door: this build"
            " did not set cfg(shared_generics), or nm did not demangle",
            file=sys.stderr,
        )
        return 1
    red = 0
    for rlib in editor:
        for sym in doors(defined(rlib)):
            print(f"{os.path.basename(rlib)} code-generates {sym}")
            red = 1
    if red:
        print(
            "check-mono-anchors: editor-core instantiates a verb door the anchors in"
            " crates/verbs/src/mono_anchors.rs do not; anchor it there",
            file=sys.stderr,
        )
    else:
        print(
            f"check-mono-anchors OK: verbs defines {anchored} anchored door instances,"
            f" and none of {len(editor)} editor-core rlib(s) defines one"
        )
    return red


def selftest() -> None:
    listing = "\n".join([
        "0000 T <verbs::verb::Boolean>::run_pair::<topo::AtRestBody<f64>>",
        "0000 t <verbs::verb::Blend<f64>>::run",
        "0000 T <verbs::verb::Split<geom_core::Sym<f64>>>::run_split",
        "0000 W <verbs::verb::Extrude<f64>>::run_profile::<x>",
        "0000 T <verbs::verb::Blend<f64>>::run_inner",
        "0000 T <verbs::verb::Boolean>::run_pair_inner",
        "0000 D <verbs::verb::Blend<f64>>::run",
        "0000 T <verbs::verb::Revolve<f64>>::run",
        "U <verbs::verb::Boolean>::run_pair",
    ])
    got = doors(listing)
    assert got == [
        "<verbs::verb::Blend<f64>>::run",
        "<verbs::verb::Boolean>::run_pair::<topo::AtRestBody<f64>>",
        "<verbs::verb::Extrude<f64>>::run_profile::<x>",
        "<verbs::verb::Split<geom_core::Sym<f64>>>::run_split",
    ], got
    print("check-mono-anchors selftest ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    elif len(sys.argv) == 3:
        sys.exit(main(sys.argv[1], sys.argv[2]))
    else:
        print(__doc__, file=sys.stderr)
        sys.exit(2)
