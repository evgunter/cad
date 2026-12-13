#!/usr/bin/env python3
"""review-9159-r1: mutants on geom (conic.rs, polynomial.rs). Each is one
textual replacement; the geom conic/cover rows (slow set included) judge it."""
import subprocess, sys, json, os
R = '/home/user/cad'
C = 'crates/geom/src/curves/conic.rs'; P = 'crates/geom/src/curves/conic/polynomial.rs'
M = [
 ('offsets_first_sign', C, "    (-(c0 * d + s0 * s), c0 * s - s0 * d)\n}\n\n/// **`(sin, cos)` of an arc-held", "    (-(c0 * d - s0 * s), c0 * s - s0 * d)\n}\n\n/// **`(sin, cos)` of an arc-held"),
 ('offsets_second_sign', C, "    (-(c0 * d + s0 * s), c0 * s - s0 * d)\n}\n\n/// **`(sin, cos)` of an arc-held", "    (-(c0 * d + s0 * s), c0 * s + s0 * d)\n}\n\n/// **`(sin, cos)` of an arc-held"),
 ('offsets_cancelling_form', C, "    let d = T::from_f64(2.0) * sh.powi(2);\n    (-(c0 * d + s0 * s), c0 * s - s0 * d)", "    let d = T::from_f64(2.0) * sh.powi(2);\n    let _ = d;\n    let (sn, cs) = t.sin_cos();\n    let _ = s;\n    ((c0 * cs - s0 * sn) - c0, (s0 * cs + c0 * sn) - s0)"),
 ('anomaly_sign', C, "    (s0 * c + c0 * s, c0 * c - s0 * s)\n}\n\n/// A sine or a cosine as computed", "    (s0 * c + c0 * s, c0 * c + s0 * s)\n}\n\n/// A sine or a cosine as computed"),
 ('position_turn_sign', P, "Held::Arc { phase: (c0, s0) } => (x * c0 + y * s0, y * c0 - x * s0),", "Held::Arc { phase: (c0, s0) } => (x * c0 + y * s0, y * c0 + x * s0),"),
 ('position_turn_identity', P, "Held::Arc { phase: (c0, s0) } => (x * c0 + y * s0, y * c0 - x * s0),", "Held::Arc { phase: (c0, s0) } => { let _ = (c0, s0); (x, y) }"),
 ('turned_magnitudes_identity', P, "(mx * c0.abs() + my * s0.abs(), my * c0.abs() + mx * s0.abs())", "{ let _ = (c0, s0); (mx, my) }"),
 ('turned_magnitudes_zero', P, "(mx * c0.abs() + my * s0.abs(), my * c0.abs() + mx * s0.abs())", "{ let _ = (c0, s0); (mx * T::from_f64(1e-3), my * T::from_f64(1e-3)) }"),
 ('sqdist_turn_identity', P, "                core::array::from_fn(|i| up[i] * exact(c0) + vp[i] * exact(s0)),\n                core::array::from_fn(|i| vp[i] * exact(c0) - up[i] * exact(s0)),", "                { let _ = (c0, s0); up },\n                vp,"),
 ('sqdist_turn_uncharged', P, "                core::array::from_fn(|i| up[i] * exact(c0) + vp[i] * exact(s0)),\n                core::array::from_fn(|i| vp[i] * exact(c0) - up[i] * exact(s0)),", "                core::array::from_fn(|i| exact((up[i] * exact(c0) + vp[i] * exact(s0)).value)),\n                core::array::from_fn(|i| exact((vp[i] * exact(c0) - up[i] * exact(s0)).value)),"),
 ('form_keeps_phase', P, "            Held::Arc { .. } => Held::Arc {\n                phase: (T::one(), T::zero()),\n            },", "            Held::Arc { phase } => Held::Arc { phase },"),
 ('reseam_not_identity', C, "        if let Held::Arc { .. } = self.held {\n            return *self;\n        }\n        let turn = sin.abs() - cos.abs();", "        let turn = sin.abs() - cos.abs();"),
 ('quarter_phase_no_negation', C, "(turn.select_le_zero(c0, s0), turn.select_le_zero(s0, -c0))", "(turn.select_le_zero(c0, s0), turn.select_le_zero(s0, c0))"),
 ('quarter_moves_anchor', C, "Held::Arc { .. } => Frame::select_le_zero(turn, f, turned).with_origin(f.origin()),", "Held::Arc { .. } => Frame::select_le_zero(turn, f, turned).with_origin(f.origin() + turned.u_ref() * T::from_f64(1e-9)),"),
 ('half_phase_cos_kept', C, "(back.select_le_zero(c0, -c0), back.select_le_zero(s0, -s0))\n            }),\n            ..*self", "(back.select_le_zero(c0, c0), back.select_le_zero(s0, -s0))\n            }),\n            ..*self"),
 ('major_phase_sign', C, "Held::Arc { phase: (c0, s0) } => azimuth::of_unit_pair(c0, T::zero() - s0),", "Held::Arc { phase: (c0, s0) } => azimuth::of_unit_pair(c0, s0),"),
 ('azimuth_y_sign', C, "Azimuth::of(c0 * (wv * a) - s0 * (wu * b), c0 * (x * b) + s0 * (y * a))", "Azimuth::of(c0 * (wv * a) + s0 * (wu * b), c0 * (x * b) + s0 * (y * a))"),
 ('azimuth_y_from_full_coords', C, "Azimuth::of(c0 * (wv * a) - s0 * (wu * b), c0 * (x * b) + s0 * (y * a))", "Azimuth::of(c0 * (y * a) - s0 * (x * b), c0 * (x * b) + s0 * (y * a))"),
 ('semi_diameters_identity', C, "Held::Arc { phase: (c0, s0) } => (u * c0 + v * s0, v * c0 - u * s0),", "Held::Arc { phase: (c0, s0) } => { let _ = (c0, s0); (u, v) }"),
 ('harmonic_single_step', C, "(0..k).fold((c, s), |(c, s), _| (c * c0 + s * s0, s * c0 - c * s0))", "(0..k.min(1)).fold((c, s), |(c, s), _| (c * c0 + s * s0, s * c0 - c * s0))"),
 ('harmonic_wrong_way', C, "(0..k).fold((c, s), |(c, s), _| (c * c0 + s * s0, s * c0 - c * s0))", "(0..k).fold((c, s), |(c, s), _| (c * c0 - s * s0, s * c0 + c * s0))"),
 ('principal_anomaly_identity', C, "    fn principal_anomaly(&self, t: T) -> (T, T) {\n        self.basis(t).0\n    }", "    fn principal_anomaly(&self, t: T) -> (T, T) {\n        t.sin_cos()\n    }"),
 ('running_anomaly_identity', C, "            Held::Arc { phase: (c0, s0) } => {\n                let (c0, s0) = (Rounded::exact(c0), Rounded::exact(s0));\n                (s0 * c + c0 * s, c0 * c - s0 * s)\n            }", "            Held::Arc { phase: (c0, s0) } => { let _ = (c0, s0); (s, c) }"),
 ('summand_reach_no_offsets', C, "(two * t0.abs().max(t1.abs())).min(two + two) + self.speed_lo() / self.speed_hi()", "{ let _ = (t0, t1, two); self.speed_lo() / self.speed_hi() }"),
 ('summand_reach_no_anchor_term', C, "(two * t0.abs().max(t1.abs())).min(two + two) + self.speed_lo() / self.speed_hi()", "(two * t0.abs().max(t1.abs())).min(two + two)"),
 ('summand_reach_centre_value', C, "(two * t0.abs().max(t1.abs())).min(two + two) + self.speed_lo() / self.speed_hi()", "{ let _ = (t0, t1); two }"),
 ('readback_zero', C, "                p.norm() * self.speed_hi() / self.speed_lo()", "                { let _ = p; T::zero() }"),
 ('readback_no_ratio', C, "                p.norm() * self.speed_hi() / self.speed_lo()", "                p.norm()"),
 ('speed_at_no_phase', C, "    fn speed_at(&self, theta: T) -> T {\n        let ((sin, cos), _) = self.basis(theta);", "    fn speed_at(&self, theta: T) -> T {\n        let (sin, cos) = theta.sin_cos();"),
 ('speed_over_no_phase', C, "        let ((sin, cos), _) = self.basis(crate::mid_param(t0, t1));\n        let s = (sin.abs() + h).min(T::one());", "        let (sin, cos) = crate::mid_param(t0, t1).sin_cos();\n        let s = (sin.abs() + h).min(T::one());"),
 ('gauge_no_phase', C, "            self.point_at(theta),\n            self.basis(theta).0,", "            self.point_at(theta),\n            theta.sin_cos(),"),
 ('derivative_no_phase', C, "    fn derivative_at(&self, theta: T) -> Vec3<T> {\n        let ((s, c), v_ref) = self.basis(theta);", "    fn derivative_at(&self, theta: T) -> Vec3<T> {\n        let ((s, c), v_ref) = (theta.sin_cos(), self.at.v_ref());"),
 ('second_derivative_no_phase', C, "    fn second_derivative_at(&self, theta: T) -> Vec3<T> {\n        let ((s, c), v_ref) = self.basis(theta);", "    fn second_derivative_at(&self, theta: T) -> Vec3<T> {\n        let ((s, c), v_ref) = (theta.sin_cos(), self.at.v_ref());"),
 ('reversed_keeps_sine', C, "held: self.held.with_phase(|(c0, s0)| (c0, -s0)),", "held: self.held.with_phase(|(c0, s0)| (c0, s0)),"),
]
which = sys.argv[1]            # 'geom' or a cargo test command suffix label
only = sys.argv[2:] 
out = open(f'/root/.local/share/cad-work/review-9159-r1/mutants/results-{which}.txt', 'a')
cmds = {
 'geom': ['cargo', 'nextest', 'run', '-p', 'geom', '--ignore-default-filter', '--no-fail-fast', '-E', 'test(/conic|cover|anchor|held|seam|ellipse|polynomial|door|azimuth|gauge|restate|reverse|boxes|extent|same_content|speed/) & not test(review_9159)'],
}
for name, path, old, new in M:
    if only and name not in only: continue
    full = os.path.join(R, path); src = open(full).read()
    if src.count(old) != 1:
        out.write(f"{name}: PATTERN COUNT {src.count(old)} (not applied)\n"); out.flush(); continue
    open(full, 'w').write(src.replace(old, new))
    try:
        r = subprocess.run(cmds[which], cwd=R, capture_output=True, text=True, timeout=1500)
        log = r.stdout + r.stderr
        if 'error: could not compile' in log or 'error[E' in log:
            errs = [l for l in log.split('\n') if l.startswith('error')][:3]
            out.write(f"{name}: DOES NOT COMPILE {errs}\n")
        else:
            fails = sorted(set(l.split('] ')[-1].strip() for l in log.split('\n') if l.strip().startswith('FAIL [') or l.strip().startswith('TIMEOUT [') or l.strip().startswith('SIGABRT')))
            summ = [l for l in log.split('\n') if 'Summary' in l]
            out.write(f"{name}: {'KILLED' if fails else 'SURVIVED'} ({len(fails)} failing) {summ[-1].strip() if summ else ''}\n")
            for f_ in fails[:8]: out.write(f"    {f_[:170]}\n")
    except subprocess.TimeoutExpired:
        out.write(f"{name}: TIMEOUT\n")
    finally:
        open(full, 'w').write(src)
    out.flush()
