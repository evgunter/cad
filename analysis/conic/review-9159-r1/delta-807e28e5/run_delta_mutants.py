#!/usr/bin/env python3
"""review-9159-r1 delta (head 807e28e5d7): mutants re-spelt on Turn, the foot
read and anchored_level; judged by geom's conic/cover/phase/polynomial rows."""
import subprocess, sys, os, time
R = '/home/user/cad'
C = 'crates/geom/src/curves/conic.rs'
M = [
 ('turn_back_sign', C, "Some((c0, s0)) => (x * c0 + y * s0, y * c0 - x * s0),", "Some((c0, s0)) => (x * c0 + y * s0, y * c0 + x * s0),"),
 ('turn_back_identity', C, "Some((c0, s0)) => (x * c0 + y * s0, y * c0 - x * s0),", "Some((c0, s0)) => { let _ = (c0, s0); (x, y) }"),
 ('turn_on_sign', C, "Some((c0, s0)) => (x * c0 - y * s0, x * s0 + y * c0),", "Some((c0, s0)) => (x * c0 + y * s0, x * s0 + y * c0),"),
 ('magnitudes_identity', C, "Some((c0, s0)) => (mx * c0.abs() + my * s0.abs(), my * c0.abs() + mx * s0.abs()),", "Some((c0, s0)) => { let _ = (c0, s0); (mx, my) }"),
 ('magnitudes_small', C, "Some((c0, s0)) => (mx * c0.abs() + my * s0.abs(), my * c0.abs() + mx * s0.abs()),", "Some((c0, s0)) => { let _ = (c0, s0); (mx * T::from_f64(1e-3), my * T::from_f64(1e-3)) }"),
 ('back_rounded_uncharged', C, "error: exact_at.select_le_zero(carried, charged.error),", "error: exact_at.select_le_zero(carried, carried),"),
 ('back_rounded_second_sign', C, "                    Self::combine(y, c0, -x, s0, at),", "                    Self::combine(y, c0, x, s0, at),"),
 ('on_rounded_first_sign', C, "                    Self::combine(x, c0, -y, s0, at),", "                    Self::combine(x, c0, y, s0, at),"),
 ('foot_radial', C, "                t - level * half * ((a - b) * (a + b)) * (sin * cos) / speed2", "                { let _ = (level, half, sin, cos, speed2, a, b); t }"),
 ('foot_sign', C, "                t - level * half * ((a - b) * (a + b)) * (sin * cos) / speed2", "                t + level * half * ((a - b) * (a + b)) * (sin * cos) / speed2"),
 ('foot_double_step', C, "                t - level * half * ((a - b) * (a + b)) * (sin * cos) / speed2", "                t - level * ((a - b) * (a + b)) * (sin * cos) / speed2 + half * T::zero()"),
 ('foot_no_phase', C, "                let ((sin, cos), _) = self.basis(t);\n                let speed2", "                let (sin, cos) = t.sin_cos();\n                let speed2"),
 ('level_norm_defect', C, "        two * (c0 * du + s0 * dv) + (du.powi(2) + dv.powi(2)),", "        two * (c0 * du + s0 * dv) + (du.powi(2) + dv.powi(2)) + (c0.powi(2) + s0.powi(2) - T::one()),"),
 ('level_half', C, "        two * (c0 * du + s0 * dv) + (du.powi(2) + dv.powi(2)),", "        (c0 * du + s0 * dv) + (du.powi(2) + dv.powi(2)),"),
 ('offsets_first_sign', C, "(-(c0 * d + s0 * s), c0 * s - s0 * d)", "(-(c0 * d - s0 * s), c0 * s - s0 * d)"),
 ('quarter_phase_no_negation', C, "(turn.select_le_zero(c0, s0), turn.select_le_zero(s0, -c0))", "(turn.select_le_zero(c0, s0), turn.select_le_zero(s0, c0))"),
 ('summand_reach_centre_value', C, "(two * t0.abs().max(t1.abs())).min(two + two) + self.speed_lo() / self.speed_hi()", "{ let _ = (t0, t1); two }"),
 ('summand_reach_no_offsets', C, "(two * t0.abs().max(t1.abs())).min(two + two) + self.speed_lo() / self.speed_hi()", "{ let _ = (t0, t1, two); self.speed_lo() / self.speed_hi() }"),
]
only = sys.argv[1:]
out = open(os.path.join(os.path.dirname(__file__), 'results-delta-geom.txt'), 'a')
cmd = ['cargo', 'nextest', 'run', '-p', 'geom', '--ignore-default-filter', '--no-fail-fast', '-E', 'test(/conic|cover|anchor|held|seam|ellipse|polynomial|door|azimuth|gauge|restate|reverse|phase|mirror|foot|turn/) & not test(review_9159)']
t0 = time.time()
for name, path, old, new in M:
    if only and name not in only: continue
    if time.time() - t0 > 40 * 60: out.write(f"{name}: UNRUN (45 min cap)\n"); out.flush(); continue
    full = os.path.join(R, path); src = open(full).read()
    if src.count(old) < 1: out.write(f"{name}: PATTERN COUNT 0\n"); out.flush(); continue
    open(full, 'w').write(src.replace(old, new, 1) if name not in ('offsets_first_sign',) else src.replace(old, new, 1))
    try:
        r = subprocess.run(cmd, cwd=R, capture_output=True, text=True, timeout=900)
        log = r.stdout + r.stderr
        if 'could not compile' in log:
            out.write(f"{name}: DOES NOT COMPILE {[l for l in log.split(chr(10)) if l.startswith('error')][:2]}\n")
        else:
            fails = sorted(set(l.split('] ')[-1].strip() for l in log.split('\n') if l.strip().startswith(('FAIL [', 'TIMEOUT ['))))
            summ = [l.strip() for l in log.split('\n') if 'Summary' in l]
            out.write(f"{name}: {'KILLED' if fails else 'SURVIVED'} ({len(fails)} failing; pattern occurrences {src.count(old)}) {summ[-1] if summ else ''}\n")
            for f_ in fails[:6]: out.write(f"    {f_[:160]}\n")
    except subprocess.TimeoutExpired:
        out.write(f"{name}: TIMEOUT\n")
    finally:
        open(full, 'w').write(src)
    out.flush()
