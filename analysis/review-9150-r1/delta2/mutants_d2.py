#!/usr/bin/env python3
"""Review 9150 r1, second delta (8aae2c2c7): r1's D2 survivors, the old fold (D1), and extent_rounded's wide charge,
against polynomial_rows. Usage: mutants_d2.py TREE OUT"""
import subprocess, sys
tree, out = sys.argv[1], sys.argv[2]
path = tree + '/crates/geom/src/curves/conic/polynomial.rs'
orig = open(path).read()
M = [
 ("d1-old-fold", "c(0, 0) - a * (kc.square() - ks.square()) - c(1, 1) * (kc * ks) + m * defect;", "c(0, 0) + m - c(2, 0) * kc.square() - c(0, 2) * ks.square() - c(1, 1) * (kc * ks);"),
 ("split-rest-bounds-dropped", "let rest = amp.magnitude();", "let rest = amp.value.abs();"),
 ("turn-sups-one-about-anchor", "Held::Arc { phase: (c0, s0) } => (T::one() + c0.abs(), T::one() + s0.abs()),", "Held::Arc { phase: (c0, s0) } => { let _ = (c0, s0); (T::one(), T::one()) }"),
 ("anchor-extremes-coefficient-bounds-dropped", "        (lo.with_charge(inputs), hi.with_charge(inputs))", "        let inputs = match self.held { Held::Centre => inputs, Held::Arc { .. } => T::zero() };\n        (lo.with_charge(inputs), hi.with_charge(inputs))"),
 ("anchor-extremes-chain-ops-dropped", "(h + off(trough), h + off(crest))", "(h + off(exact(trough.value)), h + off(exact(crest.value)))"),
 ("extent-wide-misjudge-charge-dropped", "let all = wider.max(crest.error).max(trough.error) + rounding_charge(self.swing());", "let all = wider.max(crest.error).max(trough.error);"),
 ("extent-wide-all-dropped", "Rounded::select_le_zero(wide, hi, exact(wide_hi).with_charge(all)),", "Rounded::select_le_zero(wide, hi, exact(wide_hi)),"),
]
res = open(out, 'w')
for name, old, new in M:
    if orig.count(old) != 1:
        print(name, "PATTERN-COUNT", orig.count(old), file=res, flush=True); continue
    open(path, 'w').write(orig.replace(old, new))
    r = subprocess.run(["cargo", "nextest", "run", "-p", "geom", "--profile", "ci", "--ignore-default-filter", "-E", "test(polynomial_rows)"], cwd=tree, capture_output=True, text=True)
    txt = r.stdout + r.stderr
    if "could not compile" in txt: verdict = "BUILD-ERROR " + txt[txt.find("error"):][:200].replace("\n", " ")
    elif r.returncode == 0: verdict = "SURVIVED"
    else: verdict = "KILLED by " + ",".join(sorted(set(l.split("polynomial_rows::")[1].strip() for l in txt.splitlines() if l.strip().startswith("FAIL") and "polynomial_rows::" in l)))
    print(name, verdict, file=res, flush=True)
open(path, 'w').write(orig)
print("done", file=res, flush=True)
