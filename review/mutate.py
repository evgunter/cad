import sys
root=sys.argv[1]
def sub(f,pairs):
    p=root+'/'+f; s=open(p).read()
    for a,b in pairs:
        assert s.count(a)==1,(f,a,s.count(a)); s=s.replace(a,b)
    open(p,'w').write(s)
G='crates/geom/src/surfaces/screw_fit/straight.rs'
sub(G,[
('use super::{ScrewNet, point, up};','''use super::{ScrewNet, point, up};

/// Review probe: whether mutant `n` is on (`MUT`).
pub fn mutant(n: u32) -> bool {
    static M: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("MUT").ok().and_then(|s| s.parse().ok())) == Some(n)
}'''),
('let reach = region.ok()?.farthest_from(&crate::cover::Site::Line(axis));','''let reach = region.ok()?.farthest_from(&crate::cover::Site::Line(axis));
        let reach = if mutant(6) { reach * point(0.9) } else { reach };'''),
('let slope = geom_core::interval::middle_of(along / climb);','let slope = geom_core::interval::middle_of(along / climb) * if mutant(1) { -1.0 } else { 1.0 };'),
('let round = step + left * reach;','let round = if mutant(10) { step } else { step + left * reach };'),
('let world = point(up(1.0, self.skew));','let world = point(if mutant(9) { 1.0 } else { up(1.0, self.skew) });'),
('hi(size(turn * reach, climb))','hi(if mutant(2) { turn * reach } else { size(turn * reach, climb) })'),
('hi(two * left * step + left.powi(2) * reach)','hi(if mutant(5) { Interval::zero() } else if mutant(21) { two * left * step } else { two * left * step + left.powi(2) * reach })'),
('hi(turn * round),','hi(turn * round * point(if mutant(3) { 0.5 } else { 1.0 })),'),
('hi(turn.powi(2) * reach),','hi(turn.powi(2) * reach * point(if mutant(4) { 0.5 } else { 1.0 })),'),
('self.of.screw.rate() * climb * (ax * by - ay * bx) + climb * held,','self.of.screw.rate() * climb * (ax * by - ay * bx) * point(if mutant(8) { -1.0 } else { 1.0 }) + climb * held,'),
('stray: self.strays().ok()?.hull_sup,','stray: self.strays().ok()?.hull_sup * if mutant(7) { 0.0 } else { 1.0 },'),
])
sub('crates/geom/src/surfaces/screw_fit.rs',[('pub use straight::StraightWall;','pub use straight::{StraightWall, mutant};')])
M='geom::surfaces::screw_fit::mutant'
sub('crates/mesh/src/nurbs_cert.rs',[
('bound + 2.0 * self.stray',f'bound + if {M}(11) {{ 1.0 }} else {{ 2.0 }} * self.stray'),
('        if self.lean.plane.is_none() {',f'        if self.lean.plane.is_none() || {M}(12) {{'),
('    MAX_RESIDUAL_SQ.sqrt()\n}',f'    if {M}(13) {{ ASPECT_CAP }} else {{ MAX_RESIDUAL_SQ.sqrt() }}\n}}'),
('(k.is_finite() && k > 0.0 && c.is_finite()).then_some((k, c))',f'let c = if {M}(14) {{ 0.0 }} else {{ c }};\n    (k.is_finite() && k > 0.0 && c.is_finite()).then_some((k, c))'),
('v: ((-wall.slope).min(0.0), wall.end + (-wall.slope).max(0.0)),',f'v: if {M}(15) {{ (0.0, wall.end) }} else {{ ((-wall.slope).min(0.0), wall.end + (-wall.slope).max(0.0)) }},'),
('(su, sv + self.slope.abs() * su)',f'(su, sv + if {M}(16) {{ 0.0 }} else {{ self.slope.abs() * su }})'),
('let s = self.split(&self.patch(), budget);',f'let s = if {M}(22) {{ self.patch().split_steps(budget) }} else {{ self.split(&self.patch(), budget) }};'),
('hv: hv.min(most),',f'hv: if {M}(23) {{ hv }} else {{ hv.min(most) }},'),
('let left = self.muu.mul_add(-width.powi(2), budget);',f'let left = if {M}(24) {{ budget }} else {{ self.muu.mul_add(-width.powi(2), budget) }};'),
('                Some(_) => None,\n            };\n            let one',f'                Some(_) => if {M}(28) {{ straight_grid(surface) }} else {{ None }},\n            }};\n            let one'),
])
sub('crates/mesh/src/chords.rs',[
('Ok(speeds) => self.lean.speeds(speeds),',f'Ok(speeds) => if {M}(18) {{ speeds }} else {{ self.lean.speeds(speeds) }},'),
('self.lean.laid((p.x, p.y))',f'if {M}(17) {{ (p.x, p.y) }} else {{ self.lean.laid((p.x, p.y)) }}'),
])
sub('crates/mesh/src/join.rs',[('let point = row.point(surface, (m[0], m[1]));',f'let point = if {M}(20) {{ surface.eval(m[0], m[1]) }} else {{ row.point(surface, (m[0], m[1])) }};')])
sub('crates/mesh/src/trimmed.rs',[
('|uv| self.row.point(surface, uv),',f'|uv: (f64, f64)| if {M}(19) {{ surface.eval(uv.0, uv.1) }} else {{ self.row.point(surface, uv) }},'),
('return merged.first().map_or(Ok(Vec::new()), |&i| Err(i));',f'return if {M}(25) {{ Ok(Vec::new()) }} else {{ merged.first().map_or(Ok(Vec::new()), |&i| Err(i)) }};'),
('                            let s = self.row.point(surface, (u, v));',f'                            let s = if {M}(27) {{ surface.eval(u, v) }} else {{ self.row.point(surface, (u, v)) }};'),
])
print("ok")
