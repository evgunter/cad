#!/usr/bin/env python3
import subprocess, sys, os, re
W = '/home/user/review-mut'; F = W + '/crates/profile/src/sugar.rs'
orig = subprocess.run(['git', '-C', W, 'show', 'HEAD:crates/profile/src/sugar.rs'], capture_output=True, text=True).stdout
M = {
 'M1-centre-by-difference-of-squares': [("Ok(OffsetCentres::crossing(placed.crossings().to_vec()))",
   "{ let _ = placed; let along = (dist.powi(2) + r1.powi(2) - r2.powi(2)) / (dist + dist); let h = (r1.powi(2) - along.powi(2)).sqrt(); let e = (other.center - self.center) * (T::one() / dist); let foot = self.center + e * along; let n = left_normal(e); Ok(OffsetCentres::crossing(vec![foot + n * h, foot - n * h])) }")],
 'M2-rho-classified-on-incoming-only': [("        let Some(arc) = leg.arc else { continue };\n        let rho = offset_radius(&arc, sgn, radius);\n        match decide(Gate::FilletEnclosingCarrier",
   "        let Some(arc) = leg.arc else { continue };\n        if matches!(leg.side, FilletLeg::Outgoing) { continue; }\n        let rho = offset_radius(&arc, sgn, radius);\n        match decide(Gate::FilletEnclosingCarrier")],
 'M3-fit-read-about-the-stored-joint': [("let theta = Self::turned(arc, self.side, center);", "let theta = Self::turned(arc, self.side, tangent);")],
 'M4-zero-fit-keeps-the-computed-joint': [("let t1 = if fit_in == Sign::Zero { head } else { t1 };", "let _ = head;"), ("let t2 = if fit_out == Sign::Zero { next } else { t2 };", "let _ = next;")],
 'M5a-reach-sign-flipped-on-incoming': [("FilletLeg::Incoming => -turn * across,", "FilletLeg::Incoming => turn * across,")],
 'M5b-reach-sign-flipped-on-outside-tangency': [("let turn = arc.sweep.sign::<T>();\n                match self.side {\n                    FilletLeg::Incoming => -turn * across,",
   "let turn = arc.sweep.sign::<T>();\n                let across = across.copysign(across * (arc.radius - (center - arc.center).norm_squared().sqrt()));\n                match self.side {\n                    FilletLeg::Incoming => -turn * across,")],
 'M6-fit-min-replaced-by-R': [("margin: arc.radius.min(rho) * angle,", "margin: { let _ = rho; arc.radius * angle },")],
 'M7-fit-min-replaced-by-rho': [("margin: arc.radius.min(rho) * angle,", "margin: rho * angle,")],
 'M8a-zero-landing-incoming-only': [("let t2 = if fit_out == Sign::Zero { next } else { t2 };", "let _ = next;")],
 'M8b-zero-landing-outgoing-only': [("let t1 = if fit_in == Sign::Zero { head } else { t1 };", "let _ = head;")],
 'M9-turned-unsigned-sweep': [("FilletLeg::Incoming => signed_swept(at, arc.corner_angle, turn),\n            FilletLeg::Outgoing => signed_swept(arc.corner_angle, at, turn),",
   "FilletLeg::Incoming => swept(at, arc.corner_angle, turn),\n            FilletLeg::Outgoing => swept(arc.corner_angle, at, turn),")],
 'M10-coincident-side-swapped': [("        [Some(a), None] => (Some(FilletLeg::Incoming), a),\n        [None, Some(b)] => (Some(FilletLeg::Outgoing), b),\n        [Some(a), Some(_)] => (None, a),",
   "        [Some(a), None] => (Some(FilletLeg::Outgoing), a),\n        [None, Some(b)] => (Some(FilletLeg::Incoming), b),\n        [Some(a), Some(_)] => (None, a),")],
 'M11-tangent-takes-crossings': [("if external == Sign::Zero || internal == Sign::Zero {\n            // Decided tangent", "if false {\n            // Decided tangent")],
}
only = sys.argv[1:] 
log = open('/home/user/review-scratch/mutants.log', 'a')
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/review-target-mut')
for name, reps in M.items():
    if only and name.split('-')[0] not in only: continue
    s = orig
    for a, b in reps:
        assert s.count(a) == 1, (name, a, s.count(a))
        s = s.replace(a, b)
    open(F, 'w').write(s)
    for eps in ('1e-9', '1e-12', '1e-6'):
        r = subprocess.run(['cargo', 'nextest', 'run', '--profile', 'ci', '--ignore-default-filter', '-p', 'profile', '--no-fail-fast'], cwd=W, env=dict(env, CAD_TOLERANCE_EPS=eps), capture_output=True, text=True)
        out = r.stdout + r.stderr
        if 'error: could not compile' in out or 'error[E' in out:
            log.write('%s eps %s: DOES NOT COMPILE\n%s\n' % (name, eps, '\n'.join(l for l in out.split('\n') if l.startswith('error'))[:800])); log.flush(); break
        fails = sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(\S+\) (\S+ \S+)', out, re.M)) - {'profile::all raw_door_census::no_production_source_writes_a_vertex_table'})
        summ = re.findall(r'Summary.*', out)
        log.write('%s eps %s: %d red%s\n' % (name, eps, len(fails), ''.join('\n      ' + f for f in fails[:60]))); log.flush()
open(F, 'w').write(orig)
log.write('ALL DONE\n'); log.close()
