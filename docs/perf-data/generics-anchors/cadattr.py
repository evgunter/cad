"""Attribute cargo-llvm-lines rows to the crate that DEFINES each function.

usage: python3 -I cadattr.py <llvm-lines.txt> <own-crate (underscored, or 'all' for an integration test)>
"""

import re
import sys
import collections

WS = set(
    "quantity geom_core geom bvh profile geom_brep topo sweep verbs mesh editor_core pncad pncad_py "
    "step_export step_import stl source_scope test_utils speed_reference viewer "
    "interval_transcendentals".split()
)
STD = {"core", "alloc", "std", "proc_macro", "compiler_builtins", "hashbrown"}
ROW = re.compile(r"^\s*(\d+)\s+(?:\([^)]*\) +)?(\d+)\s+(?:\([^)]*\) +)?(.*)$")
HASH = re.compile(r"\[[0-9a-f]{6,}\]")


def erase(name):
    """Drop generic argument lists, keep qualified-self brackets."""
    out = []
    i = 0
    n = len(name)
    while i < n:
        c = name[i]
        if c == "<" and i > 0 and (name[i - 1].isalnum() or name[i - 1] in "_:"):
            depth = 0
            while i < n:
                if name[i] == "<":
                    depth += 1
                elif name[i] == ">":
                    depth -= 1
                    if depth == 0:
                        break
                i += 1
            i += 1
            continue
        out.append(c)
        i += 1
    return "".join(out).replace("::::", "::").replace("::{", "::{")


def head_crate(s):
    s = s.lstrip("&* ")
    for p in ("mut ", "dyn ", "const ", "unsafe ", 'extern "C" ', "fn"):
        if s.startswith(p):
            s = s[len(p) :]
    if s.startswith("[") or s.startswith("("):
        return "prim"
    if s.startswith("<"):
        return owner(s)
    m = re.match(r"[A-Za-z_][A-Za-z0-9_]*", s)
    if not m:
        return "?"
    w = m.group(0)
    if not s[len(w) :].startswith("::"):
        return "prim"
    return w


def split_qself(s):
    depth = 0
    i = 0
    as_at = None
    while i < len(s):
        c = s[i]
        if c == "<":
            depth += 1
        elif c == ">":
            depth -= 1
            if depth == 0:
                break
        elif depth == 1 and as_at is None and s.startswith(" as ", i):
            as_at = i
        i += 1
    if as_at is None:
        return s[1:i], None
    return s[1:as_at], s[as_at + 4 : i]


def norm(c):
    if c in WS or c in ("prim", "?", "drop-glue", "std", "deps", "all"):
        return c
    if c in STD:
        return "std"
    return "deps"


def owner(name):
    if name.startswith("core::ptr::drop_in_place"):
        return "drop-glue"
    if name.startswith("<"):
        st, tr = split_qself(name)
        a = norm(head_crate(st))
        b = norm(head_crate(tr)) if tr else None
        for x in (a, b):
            if x in WS:
                return x
        if a not in ("prim", "?"):
            return a
        return b or a
    return norm(head_crate(name))


def scalar(name):
    if "interval::Interval" in name:
        return "Interval"
    if "Dual<" in name:
        return "Dual"
    if "Probe" in name:
        return "Probe"
    if "<f64" in name or ", f64" in name or "f64>" in name:
        return "f64"
    return "-"


def main(path, own):
    total = None
    rows = 0
    by = collections.Counter()
    byc = collections.Counter()
    grp = collections.Counter()
    grpc = collections.Counter()
    grpo = {}
    sc = collections.Counter()
    sc_low = collections.Counter()
    for line in open(path, errors="replace"):
        m = ROW.match(line.rstrip())
        if not m:
            continue
        lines, copies, name = (
            int(m.group(1)),
            int(m.group(2)),
            HASH.sub("", m.group(3).strip()),
        )
        if name == "(TOTAL)":
            total = (lines, copies)
            continue
        rows += 1
        o = owner(name)
        if o == own:
            o = "OWN"
        by[o] += lines
        byc[o] += copies
        g = erase(name)
        grp[g] += lines
        grpc[g] += copies
        grpo[g] = o
        s = scalar(name)
        sc[s] += lines
        if o in WS:
            sc_low[s] += lines
    tl, tc = total
    print(
        f"## {path.split('/')[-1]}  total IR lines {tl:,}  fn copies {tc:,}  distinct generic fns {len(grp):,}"
    )
    for o, n in by.most_common():
        print(f"  {o:22s} {n:10,d} {100 * n / tl:5.1f}%  copies {byc[o]:8,d}")
    low = sum(n for o, n in by.items() if o in WS)
    print(f"  => defined in LOWER workspace crates: {low:,} ({100 * low / tl:.1f}%)")
    print(
        "  by scalar in the instantiation (all rows): "
        + ", ".join(f"{k} {100 * v / tl:.1f}%" for k, v in sc.most_common())
    )
    print(
        "  by scalar (lower-ws rows only): "
        + ", ".join(f"{k} {100 * v / tl:.1f}%" for k, v in sc_low.most_common())
    )
    lowg = [(n, grpc[g], grpo[g], g) for g, n in grp.items() if grpo[g] in WS]
    lowg.sort(reverse=True)
    print("  top lower-ws generic fns (lines summed over copies):")
    for n, c, o, g in lowg[:15]:
        print(f"    {n:9,d} {100 * n / tl:4.1f}% x{c:<5d} {o:11s} {g[:130]}")
    for k in (10, 50, 200):
        print(
            f"  top-{k} lower-ws generic fns = {100 * sum(x[0] for x in lowg[:k]) / tl:.1f}% of unit"
        )
    print("  top generic fns overall:")
    for g, n in grp.most_common(12):
        print(
            f"    {n:9,d} {100 * n / tl:4.1f}% x{grpc[g]:<5d} {grpo[g]:11s} {g[:130]}"
        )
    print()


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
