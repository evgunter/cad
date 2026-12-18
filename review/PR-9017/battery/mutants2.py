#!/usr/bin/env python3
import subprocess, sys, os, re
W = '/home/user/rv-mut'; F = W + '/crates/profile/src/sugar.rs'
orig = subprocess.run(['git', '-C', W, 'show', 'HEAD:crates/profile/src/sugar.rs'], capture_output=True, text=True).stdout
M = {
 'N1-turned-unsigned-sweep': [("FilletLeg::Incoming => signed_swept(at, arc.corner_angle, turn),\n            FilletLeg::Outgoing => signed_swept(arc.corner_angle, at, turn),",
   "FilletLeg::Incoming => swept(at, arc.corner_angle, turn),\n            FilletLeg::Outgoing => swept(arc.corner_angle, at, turn),")],
 'N2-zero-fit-on-the-incoming-side-keeps-the-crossing-centre': [("            (Sign::Zero, _) => (\n                at_in.landed,\n                head,\n                leg_out.tangent_point(at_in.landed, sgn, radius),\n            ),",
   "            (Sign::Zero, _) => (center, head, t2),")],
 'N3-a-centre-past-the-corner-still-decides': [("        if reach_in == Sign::Negative || reach_out == Sign::Negative {\n            continue;\n        }", "        let _ = (reach_in, reach_out);")],
 'N4-straight-leg-ignores-its-authored-ray': [("                let (dir, len) = match ray {\n                    Some(dir) => (dir, v.dot(dir)),\n                    None => v.direction_and_length(),\n                };",
   "                let _ = ray;\n                let (dir, len) = v.direction_and_length();")],
 'N5-quarter-turn-pick-inverted': [("margin: span.select_le_zero(between, near),", "margin: span.select_le_zero(near, between),")],
 'N6-clearance-read-only-to-half-the-crossings-distance': [("let reach = spread.map_or(radius, |spread| spread.min(radius));", "let reach = spread.map_or(radius, |spread| (spread * T::from_f64(0.5)).min(radius));")],
 'N7-half-turn-margin-one-arm': [("let room = T::from_computed(reach) * chord - (arm + arm);", "let room = T::from_computed(reach) * chord - arm;")],
}
only = sys.argv[1:]
log = open('/home/user/review-scratch/mutants2.log', 'a')
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/review-target-mut')
for name, reps in M.items():
    if only and name.split('-')[0] not in only: continue
    s = orig
    for a, b in reps:
        assert s.count(a) == 1, (name, a[:40], s.count(a))
        s = s.replace(a, b)
    open(F, 'w').write(s)
    for eps in ('1e-9', '1e-12'):
        r = subprocess.run(['cargo', 'nextest', 'run', '--profile', 'ci', '--ignore-default-filter', '-p', 'profile', '--no-fail-fast'], cwd=W, env=dict(env, CAD_TOLERANCE_EPS=eps), capture_output=True, text=True)
        out = r.stdout + r.stderr
        if 'error: could not compile' in out or 'error[E' in out:
            log.write('%s eps %s: DOES NOT COMPILE\n%s\n' % (name, eps, '\n'.join(l for l in out.split('\n') if l.startswith('error'))[:600])); log.flush(); break
        fails = sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(\S+\) (\S+ \S+)', out, re.M)) - {'profile::all raw_door_census::no_production_source_writes_a_vertex_table'})
        log.write('%s eps %s: %d red%s\n' % (name, eps, len(fails), ''.join('\n      ' + f for f in fails[:25]))); log.flush()
open(F, 'w').write(orig)
log.write('ALL DONE\n'); log.close()
