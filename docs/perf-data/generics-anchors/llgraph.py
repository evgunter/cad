"""Call graph of an unoptimised LLVM IR dump: which upstream generic instances does the unit's OWN code call
(the roots), and how many IR lines does each root's upstream-only subtree hold?

usage: python3 -I llgraph.py <own crate, underscored> <demangled-map.tsv> <file.ll>...
  demangled-map.tsv: "<mangled>\t<demangled>" per line (rustfilt over the symbol list).
Writes a report to stdout.
"""

import collections
import functools
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cadattr as A

own = sys.argv[1]
dm = {}
for line in open(sys.argv[2], errors="replace"):
    k, _, v = line.rstrip("\n").partition("\t")
    dm[k] = v

DEF = re.compile(r'^define [^@]*@("(?:[^"\\]|\\.)*"|[\w.$]+)\(')
REF = re.compile(r'@("(?:[^"\\]|\\.)*"|[\w.$]+)')
lines = {}
edges = collections.defaultdict(set)
inline = set()
attrs_of = {}
groups = {}
cur = None
for path in sys.argv[3:]:
    for line in open(path, errors="replace"):
        if cur is None:
            m = DEF.match(line)
            if m:
                cur = m.group(1).strip('"')
                lines[cur] = 0
                g = re.findall(r"#(\d+)", line.split(")")[-1])
                attrs_of[cur] = g
            elif line.startswith("attributes #"):
                n = line.split()[1][1:]
                groups[n] = line
            continue
        if line.startswith("}"):
            cur = None
            continue
        lines[cur] += 1
        for r in REF.findall(line):
            r = r.strip('"')
            if r != cur:
                edges[cur].add(r)
for f, gs in attrs_of.items():
    if any(
        "inlinehint" in groups.get(g, "") or "alwaysinline" in groups.get(g, "")
        for g in gs
    ):
        inline.add(f)


@functools.cache
def name(s):
    return A.HASH.sub("", dm.get(s, s))


def is_own(s):
    return (own + "::") in name(s)


LOWER = {
    "quantity",
    "geom_core",
    "geom",
    "bvh",
    "profile",
    "geom_brep",
    "topo",
    "sweep",
    "verbs",
    "mesh",
    "interval_transcendentals",
    "step_export",
}
total = sum(lines.values())
upstream = {f for f in lines if not is_own(f)}
print(
    f"functions {len(lines)}, IR lines {total}, upstream-only {sum(lines[f] for f in upstream)}"
)
if os.environ.get("SUMMARY"):
    sys.exit(0)

# Roots: upstream instances defined here and referenced by own code.
callers = collections.defaultdict(set)
for f, rs in edges.items():
    for r in rs:
        callers[r].add(f)
roots = [f for f in upstream if any(c in lines and is_own(c) for c in callers[f])]


def subtree(r):
    seen = {r}
    st = [r]
    while st:
        x = st.pop()
        for y in edges.get(x, ()):
            if y in upstream and y not in seen:
                seen.add(y)
                st.append(y)
    return seen


cov = {r: subtree(r) for r in roots}
by_owner = collections.Counter()
for r in roots:
    by_owner[A.norm(A.owner(name(r)))] += sum(lines[x] for x in cov[r])
print("root subtree lines by root owner (overlapping):", dict(by_owner.most_common()))

# Greedy: lower-ws-owned roots, nameable (no closure in the instance), by marginal coverage.
covered = set()
picked = []
cands = [r for r in roots if A.norm(A.owner(name(r))) in LOWER]
for _ in range(60):
    best, gain = None, 0
    for r in cands:
        g = sum(lines[x] for x in cov[r] - covered)
        if g > gain:
            best, gain = r, g
    if best is None:
        break
    covered |= cov[best]
    cands.remove(best)
    picked.append((best, gain))
run = 0
for r, g in picked:
    run += g
    flags = ("INLINE " if r in inline else "") + (
        "CLOSURE " if "{closure" in name(r) else ""
    )
    print(f"{g:>9} {run / total:6.1%} {flags}{name(r)[:400]}")
