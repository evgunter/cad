"""Reviewer's mutants of props/curved/spheroid.rs and its callers: each is one replacement,
run against the crate's spheroid rows; prints which rows go red."""
import subprocess, sys, re
R = sys.argv[1]
SP = f"{R}/crates/geom-brep/src/props/curved/spheroid.rs"; CU = f"{R}/crates/geom-brep/src/props/curved.rs"
M = [
 ("second rim of a side not compared", SP, "if above(ends[end], rim.level)? != Sign::Zero {", "if above(ends[end], rim.level)? != Sign::Zero && false {"),
 ("no level asked to stay above lo", SP, "above(lo, level)? == Sign::Negative || ", ""),
 ("no level asked to stay below hi", SP, " || above(level, hi)? == Sign::Negative", ""),
 ("above() not in metres", SP, "((rise * c).powi(2) + ((to.1 - from.1) * a).powi(2)).sqrt()", "(rise.powi(2) + (to.1 - from.1).powi(2)).sqrt() + (a - a) * c"),
 ("rim fit without growth", SP, "Margin::of(fit * self.growth())", "Margin::of(fit)"),
 ("lean not asked", SP, "\n                        .max(lean.abs()),", ","),
 ("meridian height not asked", SP, "\n                        .max((high - self.polar).abs())", ""),
 ("closure not asked in spheroid metres", SP, "Margin::of((next.traversal_start() - e.traversal_ends().1).norm())", "Margin::of((next.traversal_start() - next.traversal_start()).norm())"),
 ("width test dropped", SP, "            != Sign::Positive\n        {", "            != Sign::Positive && false\n        {"),
 ("length not grown", SP, "region.length * by.growth()", "region.length"),
 ("three halvings", SP, "const HALVINGS: usize = 10;", "const HALVINGS: usize = 3;"),
 ("remainder not enclosed", SP, "series + left.left_out()", "series + (left * T::zero())"),
 ("held points not carried", SP, "held: held.iter().map(|&p| self.point(p)).collect()", "held: held.to_vec()"),
 ("face drops its held points", CU, ".face(loops, held, band)?\n            .measure", ".face(loops, &[], band)?\n            .measure"),
 ("side drops its held points", CU, ".face(loops, held, band)?\n            .side", ".face(loops, &[], band)?\n            .side"),
 ("seam_loops refuses a spheroid", CU, "let read = |loops| by.face(loops, &[], band)?.gauss(band);", "let read = |loops| if true { Err(PropsError::Unimplemented) } else { by.face(loops, &[], band)?.gauss(band) };"),
 ("whole surface's radii swapped", CU, "spheroid::whole(equatorial, polar)", "spheroid::whole(polar, equatorial)"),
]
for name, path, old, new in M:
    src = open(path).read()
    if src.count(old) != 1: print(f"?? {name}: {src.count(old)} matches", flush=True); continue
    open(path, "w").write(src.replace(old, new))
    try:
        p = subprocess.run(["cargo", "test", "-p", "geom-brep", "--test", "all", "--", "spheroid"], cwd=R, capture_output=True, text=True)
        out = p.stdout + p.stderr
        red = sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED", out, re.M)))
        if "could not compile" in out: print(f"XX {name}: does not compile\n" + "\n".join(l for l in out.splitlines() if l.startswith("error"))[:400], flush=True)
        else: print(f"{'RED ' if red else 'SURVIVES'} {name}: {[r.split('::')[-1] for r in red]}", flush=True)
    finally: open(path, "w").write(src)
