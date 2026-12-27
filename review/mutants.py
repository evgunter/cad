"""Mutants of PR 11866's screen: each applied alone, the PR's rows run, then undone."""
import subprocess, sys, pathlib, re
R = pathlib.Path(__file__).resolve().parent.parent
P, M, V = (R / x for x in ("crates/geom-brep/src/curve_pair/plane.rs", "crates/profile/src/meeting.rs", "crates/profile/src/validate.rs"))
C1 = """                    if regions.part((li, si), (li, sj), band) {
                        continue;
                    }
"""
C2 = """                        if regions.part((li, si), (lj, sj), band) {
                            continue;
                        }
"""
MUT = {
 "none (baseline)": (P, "padded(band.escalate())", "padded(band.escalate())"),
 "threshold 0": (P, "padded(band.escalate())", "padded(0.0)"),
 "threshold 1 eps": (P, "padded(band.escalate())", "padded(band.zero())"),
 "threshold 2 escalations": (P, "padded(band.escalate())", "padded(2.0 * band.escalate())"),
 "stored ends left out": (P, "ends.iter().fold(whole, |held, end| held.hull(end))", "{ let _ = ends; whole }"),
 "cover replaced by the ends": (P, "ends.iter().fold(whole, |held, end| held.hull(end))", "{ let _ = whole; ends[0].hull(&ends[1]) }"),
 "low end read as high": (P, "structure_ends().map_or(f64::NAN, Ends::lo)", "structure_ends().map_or(f64::NAN, Ends::hi)"),
 "axis swapped in min": (P, "min_y: low(lo.y)", "min_y: low(lo.x)"),
 "y never parts": (P, "min_y: low(lo.y),", "min_y: f64::NEG_INFINITY,"),
 "no cover is an empty box": (P, "return SpanRegion(Aabb::poison());", "return SpanRegion(Aabb { min_x: 1.0, max_x: -1.0, min_y: 1.0, max_y: -1.0, min_z: 0.0, max_z: 0.0 });"),
 "any for all: overlap on either axis kept": (P, "!self.0.padded(band.escalate()).overlaps(&other.0)", "{ let (a, b) = (self.0.padded(band.escalate()), other.0); (a.max_x < b.min_x || b.max_x < a.min_x) && (a.max_y < b.min_y || b.max_y < a.min_y) }"),
 "read or -> and": (M, "(a.read || b.read)", "(a.read && b.read)"),
 "every pair screened": (M, "(a.read || b.read)", "true"),
 "never asked in one loop": (V, C1, ""),
 "never asked across loops": (V, C2, ""),
 "wrong partner across loops": (V, "regions.part((li, si), (lj, sj), band)", "regions.part((li, si), (lj, 0), band)"),
 "wrong partner in one loop": (V, "regions.part((li, si), (li, sj), band)", "regions.part((li, si), (li, (sj + 1) % loop_segs[li].len()), band)"),
}
pick = sys.argv[1:]
for name, (f, a, b) in MUT.items():
    if pick and name not in pick: continue
    src = f.read_text()
    assert src.count(a) == 1, (name, src.count(a))
    f.write_text(src.replace(a, b))
    try:
        r = subprocess.run("bash local-scripts/with-build-slot.sh -- cargo nextest run --cargo-quiet --profile ci -p profile -E 'not test(/rev_t4/)'", shell=True, cwd=R, capture_output=True, text=True)
        out = r.stdout + r.stderr
        fails = sorted(set(re.findall(r"FAIL \[.*?\] +(?:\(.*?\) )?(.*)", out)))
        if "could not compile" in out: fails = ["DOES NOT COMPILE " + out[-1500:]]
        print(f"{name}: {'RED' if r.returncode else 'SURVIVES'} {fails}", flush=True)
    finally:
        f.write_text(src)
