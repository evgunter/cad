#!/usr/bin/env python3
"""review-9159-r1: the key geom survivors and the anchor mutants, judged by the
section / chord / resolution rows of geom-brep, topo and sweep (fast set)."""
import subprocess, sys, os, importlib.util
R = '/home/user/cad'
spec = importlib.util.spec_from_file_location('g', os.path.join(os.path.dirname(__file__), 'run_geom_mutants.py'))
# reuse the geom mutant table without running its driver
src = open(spec.origin).read().split("which = sys.argv[1]")[0]
ns = {}; exec(src, ns); G = {m[0]: m for m in ns['M']}
I = 'crates/geom-brep/src/intersect.rs'
A = {
 'anchor_hold_removed': ('anchor_hold_removed', I, "let held = one - c.abs() * T::from_f64(0.5);", "let held = one;"),
 'anchor_step_removed': ('anchor_step_removed', I, "(f + rho * r + a * s, (c0, s0))", "{ let _ = s; (f + rho * r, (c0, s0)) }"),
 'anchor_other_side': ('anchor_other_side', I, "let rho = w * c0 + v * s0;", "let rho = w * c0 - v * s0;"),
 'anchor_xi_sign': ('anchor_xi_sign', I, "let xi = T::zero() - geom::plane_offset(q, n, f) / (r * wn);", "let xi = geom::plane_offset(q, n, f) / (r * wn);"),
}
ALL = {**G, **A}
order = sys.argv[1:]
cmd = ['cargo', 'nextest', 'run', '-p', 'geom-brep', '-p', 'topo', '-p', 'sweep', '--no-fail-fast', '-E',
       '((package(geom-brep) & test(/^carrier_resolution::|plane_cylinder|tilted_section|section_tables/)) | (package(topo) & test(/section_end_rows|seam_rows|presentation_rows/)) | (package(sweep) & test(/^section_end_poses::|^split_section_rings::|^section_ellipse_seam_poses::|^reach_split_gate_per_face::/))) & not test(review_9159)']
out = open(os.path.join(os.path.dirname(__file__), 'results-downstream.txt'), 'a')
for name in order:
    if name == 'BASELINE':
        r = subprocess.run(cmd, cwd=R, capture_output=True, text=True)
        log = r.stdout + r.stderr
        fails = sorted(set(l.split('] ')[-1].strip() for l in log.split('\n') if l.strip().startswith(('FAIL [', 'TIMEOUT ['))))
        out.write(f"BASELINE: {len(fails)} failing {[l.strip() for l in log.split(chr(10)) if 'Summary' in l][-1:]}\n")
        for f_ in fails: out.write(f"    {f_[:170]}\n")
        out.flush(); continue
    _, path, old, new = ALL[name]
    full = os.path.join(R, path); s = open(full).read()
    if s.count(old) != 1:
        out.write(f"{name}: PATTERN COUNT {s.count(old)}\n"); out.flush(); continue
    open(full, 'w').write(s.replace(old, new))
    try:
        r = subprocess.run(cmd, cwd=R, capture_output=True, text=True, timeout=3000)
        log = r.stdout + r.stderr
        if 'could not compile' in log:
            out.write(f"{name}: DOES NOT COMPILE\n")
        else:
            fails = sorted(set(l.split('] ')[-1].strip() for l in log.split('\n') if l.strip().startswith(('FAIL [', 'TIMEOUT ['))))
            summ = [l.strip() for l in log.split('\n') if 'Summary' in l]
            out.write(f"{name}: {'KILLED' if fails else 'SURVIVED'} ({len(fails)} failing) {summ[-1] if summ else ''}\n")
            for f_ in fails[:12]: out.write(f"    {f_[:170]}\n")
    except subprocess.TimeoutExpired:
        out.write(f"{name}: TIMEOUT\n")
    finally:
        open(full, 'w').write(s)
    out.flush()
