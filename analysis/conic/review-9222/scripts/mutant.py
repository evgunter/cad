#!/usr/bin/env python3
"""apply one named mutant in the mut worktree (reviewer scratch for PR 9222)."""
import sys
ROOT = '/root/.local/share/cad-work/review-9222/mut/'
M = {
 'M1': ('crates/geom/src/curves/on_carrier.rs',
        'if !self.foot_is_nearest() || self.equidistant(q) {', 'if !self.foot_is_nearest() {'),
 'M2': ('crates/geom/src/curves/on_carrier.rs',
        '        self.foot_is_nearest()\n            && self\n                .azimuth(q)', '        self\n                .azimuth(q)'),
 'M3': ('crates/geom-brep/src/chart_singularity.rs',
        'if e.carrier.equidistant(x) {', 'if false && e.carrier.equidistant(x) {'),
 'M4': ('crates/geom-brep/src/chart_singularity.rs',
        'return decide_near(geom::mid_param(t0, t1), distance, band);', 'return decide_near(t0, distance, band);'),
 'M5': ('crates/sweep/src/blend/reach.rs',
        '    if curve.equidistant(p) {\n        return Foot::Every;\n    }\n', ''),
 # reviewer's own
 'X1': ('crates/geom-brep/src/chart_singularity.rs',
        'let Some(distance) = e.carrier.distance_within(x, (t0, t1)) else {',
        'let Some(distance) = Some((e.carrier.eval(t0) - x).norm()) else {'),
 'X3': ('crates/sweep/src/blend/reach.rs',
        'Some((foot_on(&spine, p).or_refuse(at)?, ring.minor_radius()))',
        'match foot_on(&spine, p) { Foot::At(c) => Some((c, ring.minor_radius())), _ => None }'),
 'X4': ('crates/sweep/src/blend/reach.rs',
        '            Foot::Unread => Err(disagrees(\n                at,\n                "a link\'s trimline is neither a line nor a circle",\n            )),',
        '            Foot::Unread => Ok(Point3::new(T::zero(), T::zero(), T::zero())),'),
 'X5': ('crates/geom-brep/src/chart_singularity.rs',
        'return decide_near(geom::mid_param(t0, t1), distance, band);', 'return decide_near(t1, distance, band);'),
 'X6': ('crates/sweep/src/blend/reach.rs',
        '    let fa = foot_on(&link.blend.trim_a.0, p).or_refuse(at)?;',
        '    let fa = match foot_on(&link.blend.trim_a.0, p) { Foot::Every => link.blend.trim_a.0.eval(T::zero()), f => f.or_refuse(at)? };'),
 'X7': ('crates/geom-brep/src/chart_singularity.rs',
        '    let t = carrier.nearest(x, from)?;\n', '    let t = carrier.nearest(x, from).or_else(|| carrier.equidistant(x).then_some(from))?;\n'),
 'X8': ('crates/geom/src/curves/on_carrier.rs',
        '            if self.equidistant(q) {\n                return Foot {', '            if false {\n                return Foot {'),
}
name = sys.argv[1]
path, old, new = M[name]
s = open(ROOT + path).read()
assert s.count(old) == 1, (name, s.count(old))
open(ROOT + path, 'w').write(s.replace(old, new))
print('applied', name, path)
