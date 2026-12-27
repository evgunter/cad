#!/usr/bin/env python3
"""The sphere's own area of each lens of lenses.rs (ratio 1): a lens's flux
about its spheroid's centre is c*a^2 times it."""
import importlib.util, re, runpy, sys, io, contextlib
spec = importlib.util.spec_from_file_location("lensmod", "oracle_lens.py")
src = open("oracle_lens.py").read().replace("\nmain()\n", "\n")
ns = {}
exec(compile(src, "oracle_lens.py", "exec"), ns)
rows = re.findall(r"\(([-0-9.e]+), \[([^\]]+)\], \[([^\]]+)\],", open("lenses.rs").read())
print("pub const LENS_SPHERE: &[f64] = &[ // the unit sphere's area of each lens, in LENSES' order")
for k, c1, c2 in rows:
    c1 = [float(x) for x in c1.split(",")]; c2 = [float(x) for x in c2.split(",")]
    print(f"    {float(ns['lens'](1.0, c1, c2))!r},")
print("];")
