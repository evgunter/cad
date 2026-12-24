"""Delta review, D6: the reviewer's mutants of what the fix pass added, each
run against the unit's geom-brep rows at two ε. `sys.argv[1]` is the pristine
`carrier_distance.rs`, `sys.argv[2]` the pristine `cross.rs`."""
import subprocess, sys, os, re
ROOT = '/home/user/cad-fix'
CD = ROOT + '/crates/geom-brep/src/curve_face/carrier_distance.rs'
CR = ROOT + '/crates/geom-brep/src/curve_face/cross.rs'
pristine = {CD: open(sys.argv[1]).read(), CR: open(sys.argv[2]).read()}
M = [
 ("D1 a cone's reach over a run read as the greater of the two lengths, not the lesser", CD,
  "off_axis.min(up) - geom_core::bisect::reach(speed, run)", "off_axis.max(up) - geom_core::bisect::reach(speed, run)"),
 ("D2 a cone's reach over a run not lessened by the band's escalation", CD,
  "off_axis.min(up) - geom_core::bisect::reach(speed, run) - band.escalate_width().at::<T>(),", "off_axis.min(up) - geom_core::bisect::reach(speed, run),"),
 ("D3 the apex holds an end its run to which is not read off (uncertified taken as on)", CR,
  "let from_apex = |root: T| on(Run { root, end: t }) == RunReading::On;", "let from_apex = |root: T| on(Run { root, end: t }) != RunReading::Off;"),
 ("D4 the whole line's least read from the stretch's root, not its end", CD,
  "lowest: || Some(self.lowest(climb, run.end)),", "lowest: || Some(self.lowest(climb, run.root)),"),
 ("D5 a level run held by its upper bound alone (under the cone not asked)", CD,
  "matches!(over, Ok(Sign::Zero | Sign::Negative))\n            && matches!(under, Ok(Sign::Zero | Sign::Positive))", "matches!(over, Ok(Sign::Zero | Sign::Negative))"),
 ("D6 a level run's least height taken as its greatest (the upper bound too low)", CD,
  "let least = most - (to.1 - from.1).abs();", "let least = most;"),
 ("D7 a cone's foot put on the far side of the point", CD,
  "(dist, q - normal * dist, normal)", "(dist, q + normal * dist, normal)"),
 ("D8 the fall to the line's least divided by a denominator with the last term's sign turned", CD,
  "+ self.moment() * self.turn(climb);", "- self.moment() * self.turn(climb);"),
 ("D9 a split's crossing not held to the run", CD,
  "let at = crossing.max(lo).min(hi);", "let at = crossing;"),
 ("D10 any curve's run on a cone read as a line's is (the list of what is read widened)", CD,
  "|| surface.kind() == geom::SurfaceKind::Cone && carrier.as_line().is_some();", "|| surface.kind() == geom::SurfaceKind::Cone;"),
 ("D11 the lane's survivor: a level run's end in the gap dropped", CD,
  "if !crossing.is_bounded() && self.level(run, band) {\n            return as_the_ends(open);", "if !crossing.is_bounded() && self.level(run, band) {\n            return Between::Stays;"),
 ("D13 the cylinder's slope negated (the first review's surviving M11)", CD,
  "slope: Some(|t| from_axis(t).normalize().dot(turned)),", "slope: Some(|t| T::zero() - from_axis(t).normalize().dot(turned)),"),
 ("D12 the fall to the line's least left unsquared-in-sign (added, not taken off)", CD,
  "self.dist(t) - falling.powi(2) / over", "self.dist(t) + falling.powi(2) / over"),
]
only = sys.argv[3:]
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/tgt-head')
for name, f, a, b in M:
    if only and name.split()[0] not in only: continue
    assert pristine[f].count(a) == 1, (name, pristine[f].count(a))
    open(f, 'w').write(pristine[f].replace(a, b))
    out = ''
    for eps in ['1e-9', '1e-12']:
        e = dict(env, CAD_TOLERANCE_EPS=eps)
        r = subprocess.run(['cargo', 'test', '-p', 'geom-brep', '--lib', '--', 'curve_face::cone_run_rows', 'curve_face::end_rule_rows', 'curve_face::line_run_rows', 'owed_ends_rows', 'review_probe::probe_level_open', 'review_probe::probe_level_row', '--nocapture'], cwd=ROOT, env=e, capture_output=True, text=True)
        t = r.stdout + r.stderr
        if 'error[' in t or 'could not compile' in t:
            out += f'  eps {eps}: DID NOT COMPILE\n' + '\n'.join(t.splitlines()[-15:]) + '\n'; break
        failed = sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', t, re.M)))
        res = re.findall(r'test result: .*', t) + re.findall(r'^eps .*level held.*', t, re.M) + re.findall(r'^LEVELROW.*', t, re.M)
        out += f'  eps {eps}: {"RED: " + ", ".join(x.split("::")[-1] for x in failed) if failed else "SURVIVES (all rows green)"} | {res}\n'
    print(name + '\n' + out, flush=True)
    open(f, 'w').write(pristine[f])
