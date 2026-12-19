#!/usr/bin/env python3
import subprocess, sys, os, re
W = '/home/user/rv-mut'
S = 'crates/profile/src/sugar.rs'; A = 'crates/profile/src/path/arc_fillet.rs'
def orig(p): return subprocess.run(['git', '-C', W, 'show', 'HEAD:'+p], capture_output=True, text=True).stdout
O = {S: orig(S), A: orig(A)}
M = {
 'D1-the-clearance-read-to-the-other-crossing-again': (S, [("let nearer = (landed - center).norm() - (landed - far).norm();", "let nearer = (landed - center).norm() - (far - center).norm().min(radius);")]),
 'N1-turned-unsigned-sweep': (S, [("FilletLeg::Incoming => signed_swept(at, arc.corner_angle, turn),\n            FilletLeg::Outgoing => signed_swept(arc.corner_angle, at, turn),",
   "FilletLeg::Incoming => swept(at, arc.corner_angle, turn),\n            FilletLeg::Outgoing => swept(arc.corner_angle, at, turn),")]),
 'N2-zero-fit-on-the-incoming-side-keeps-the-crossing-centre': (S, [("            (Sign::Zero, _) => (\n                at_in.landed,\n                head,\n                leg_out.tangent_point(at_in.landed, sgn, radius),\n            ),",
   "            (Sign::Zero, _) => (center, head, t2),")]),
 'L1-an-undecided-candidate-always-answers': (A, [("    if !undecided.is_empty()\n        && let Pick::Undecided(k) = first_in_ladder(&joints, &undecided)\n    {", "    if !undecided.is_empty()\n        && let k = { let _ = first_in_ladder(&joints, &undecided); let _ = Pick::Joint(0); 0usize }\n    {")]),
 'L2-an-undecided-candidate-never-answers-beside-a-survivor': (A, [("    if !undecided.is_empty()\n        && let Pick::Undecided(k) = first_in_ladder(&joints, &undecided)\n    {", "    if !undecided.is_empty()\n        && joints.is_empty()\n        && let Pick::Undecided(k) = first_in_ladder(&joints, &undecided)\n    {")]),
}
only = sys.argv[1:]
log = open('/home/user/review-scratch/mutants3.log', 'a')
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/review-target-mut')
for name, (path, reps) in M.items():
    if only and name.split('-')[0] not in only: continue
    s = O[path]
    for a, b in reps:
        assert s.count(a) == 1, (name, a[:50], s.count(a))
        s = s.replace(a, b)
    open(W+'/'+path, 'w').write(s)
    for eps in ('1e-9', '1e-12', '1e-6'):
        r = subprocess.run(['cargo', 'nextest', 'run', '--profile', 'ci', '--ignore-default-filter', '-p', 'profile', '--no-fail-fast'], cwd=W, env=dict(env, CAD_TOLERANCE_EPS=eps), capture_output=True, text=True)
        out = r.stdout + r.stderr
        if 'error: could not compile' in out or 'error[E' in out:
            log.write('%s eps %s: DOES NOT COMPILE\n%s\n' % (name, eps, '\n'.join(l for l in out.split('\n') if l.startswith('error'))[:600])); log.flush(); break
        fails = sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(\S+\) (\S+ \S+)', out, re.M)))
        summ = re.findall(r'Summary.*', out)
        log.write('%s eps %s: %d red (%s)%s\n' % (name, eps, len(fails), summ[-1][:60] if summ else '?', ''.join('\n      ' + f for f in fails[:12]))); log.flush()
    open(W+'/'+path, 'w').write(O[path])
# the unmutated head, for the reds that are not a mutant's
for eps in ('1e-9', '1e-12', '1e-6'):
    r = subprocess.run(['cargo', 'nextest', 'run', '--profile', 'ci', '--ignore-default-filter', '-p', 'profile', '--no-fail-fast'], cwd=W, env=dict(env, CAD_TOLERANCE_EPS=eps), capture_output=True, text=True)
    out = r.stdout + r.stderr
    fails = sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(\S+\) (\S+ \S+)', out, re.M))); summ = re.findall(r'Summary.*', out)
    log.write('HEAD-UNMUTATED eps %s: %d red (%s)%s\n' % (eps, len(fails), summ[-1][:60] if summ else '?', ''.join('\n      ' + f for f in fails[:12]))); log.flush()
log.write('ALL DONE\n'); log.close()
