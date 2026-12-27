#!/usr/bin/env python3
"""Reviewer's mutants: each is one exact replacement in one file.  Run from
the repo root; prints which rows went red."""
import subprocess, sys, re
A = "crates/geom-brep/src/props/curved/spheroid/aslant.rs"
S = "crates/geom-brep/src/props/curved/spheroid.rs"
R = "crates/geom-brep/src/props/quad/spheroid_rim.rs"
MUTANTS = [
 ("m1 closed form: the parallels' odd half unsigned", S,
  "    up * rise * (whole - mean_to_the_pole(ratio, UnitLevel(sin, at.1)))",
  "    rise * (whole - mean_to_the_pole(ratio, UnitLevel(sin, at.1)))"),
 ("m2 remainder: a panel's remainder dropped from the sum", R,
  "            total = total + value + rest;", "            total = total + value;"),
 ("m4 remainder: the series' left-out terms dropped", R,
  "    (m, left)\n}", "    (m, pt(0.0) * left)\n}"),
 ("m5 slack: the form's rate (4|k-1|) dropped from the area", A,
  "T::from_f64(4.0) * (ratio - T::one()).abs()", "T::from_f64(0.0) * (ratio - T::one()).abs()"),
 ("m6 slack: the flux's arm a quarter", A,
  "flux: (T::from_f64(2.0) * ratio * a * square).left_out()", "flux: (T::from_f64(0.5) * ratio * a * square).left_out()"),
 ("m7 slack: quadrature edge's distance from its circle dropped", A,
  "stray: hi_or_refuse(from_the_sphere(off) + apart),", "stray: hi_or_refuse(from_the_sphere(off) + apart * pt(0.0)),"),
 ("m8 slack: closed-form edge's distance from its circle dropped", A,
  "            + of.off_the_circle(&circle.frame(), radius);", "            + of.off_the_circle(&circle.frame(), radius) * T::zero();"),
 ("m9 method: never the series beside the pole", R,
  "const CLEAR_OF_THE_POLES: f64 = 0.875;", "const CLEAR_OF_THE_POLES: f64 = 2.0;"),
 ("m11 width: an off-rectangle face's mean sine read as zero", S,
  "None => sense.signed(region.vector_area.dot(by.axis.get())) / region.area,", "None => T::zero() * region.area,"),
 ("m12 method: latitudes in the band refuse", S,
  "            Err(PropsError::Escalated { .. }) => None,\n", ""),
 ("m13 gate: on-the-spheroid's upper bound taken from the four points", A,
  "let (lo, hi) = (seen * half / most, off * half / least);", "let (lo, hi) = (seen * half / most, seen * half / least);"),
 ("m16 remainder: the last jet enclosed over half the panel", R,
  "let over = rotate(node.0, node.1, spread_cos(h), spread_sin(h));", "let over = rotate(node.0, node.1, spread_cos(0.5 * h), spread_sin(0.5 * h));"),
 ("m17 remainder: the truncation's pad not multiplied by the panel's length", R,
  "let rest = rest + pt(left) * (ri - le) * Interval::from_bounds(-1.0, 1.0);", "let rest = rest + pt(left) * (ri - le) * Interval::from_bounds(0.0, 0.0);"),
 ("m18 formula: quadrature lane's hole taken with the outer's sign (sense dropped)", A,
  "let area = whole * region.area - a.powi(2) * sense.signed(sum) + slack.area;", "let area = whole * region.area - a.powi(2) * sum + slack.area;"),
 ("m19 formula: W's jet, the recurrence's divisor", R,
  "        area.0[k] = sum / by;", "        area.0[k] = sum / (by + pt(1e-9));"),
]
only = sys.argv[1:]
for name, path, old, new in MUTANTS:
    if only and not any(name.startswith(o + " ") for o in only): continue
    src = open(path).read()
    assert src.count(old) == 1, (name, src.count(old))
    open(path, "w").write(src.replace(old, new))
    try:
        r = subprocess.run(["cargo", "nextest", "run", "--cargo-quiet", "--profile", "ci", "-p", "geom-brep",
                            "--ignore-default-filter", "--no-fail-fast", "-E", "test(spheroid) and not test(review_probe)"],
                           capture_output=True, text=True)
        out = r.stdout + r.stderr
        failed = sorted(set(re.findall(r"^\s+FAIL \[.*?\] \(.*?\) (\S+ \S+)", out, re.M)))
        built = "error: could not compile" not in out and "error[" not in out
        summ = re.findall(r"Summary.*", out)
        print(f"## {name}\n   {'BUILD FAILED' if not built else ('KILLED by ' + str(len(failed)) if failed else 'SURVIVED')} {summ[-1] if summ else ''}")
        for f in failed: print("     " + f)
        sys.stdout.flush()
    finally:
        open(path, "w").write(src)
