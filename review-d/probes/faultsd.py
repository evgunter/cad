import os,re
R=os.path.expanduser('~/.local/share/cad-work/review-d/crates/')
F='geom_core::ra_fault'
def sub(f,a,b,n=1):
    p=R+f; s=open(p).read(); assert s.count(a)==n,(f,a,s.count(a))
    open(p,'w').write(s.replace(a,b.replace('@',F)))
p=R+'geom-core/src/lib.rs'; s=open(p).read()
s+='''
#[doc(hidden)]
#[must_use]
pub fn ra_fault(n: u32) -> bool {
    static F: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("RA_FAULT").ok().and_then(|s| s.parse().ok()).unwrap_or(0)) == n
}
'''
open(p,'w').write(s)
g='geom-brep/src/'; ab=g+'pair_section/abreast.rs'; ru=g+'pair_section/ruling.rs'; co=g+'pair_section/cones.rs'; el=g+'pair_section/elliptic_marched.rs'; ss=g+'ssi.rs'; cy=g+'pair_section/cylinders.rs'
# E
sub(ab,"        if sign != Sign::Positive {\n            return Err(touch());","        if sign != Sign::Positive && !@(1) {\n            return Err(touch());")
sub(ab,"    if brackets.len() % 2 == 1 {","    if brackets.len() % 2 == 1 && !@(2) {")
sub(ab,"farthest(first, second) + swing,","if @(3) { farthest(first, second) } else { farthest(first, second) + swing },")
sub(ab,"residual(theta).abs() - swing)","residual(theta).abs() - if @(4) { T::zero() } else { swing })")
sub(ab,"    let Some(start) = (0..STATIONS).map(station).find(|&theta| shown(theta)) else {","    let Some(start) = (if @(5) { Some(station(0)) } else { (0..STATIONS).map(station).find(|&theta| shown(theta)) }) else {")
sub(ab,"        if (1..STATIONS).map(inner).any(shown) {","        if @(6) || (1..STATIONS).map(inner).any(shown) {")
sub(ab,"    (c1 - c2).norm() + ","    if @(7) { T::zero() } else { (c1 - c2).norm() } + ")
# D
sub(co,"            geom_core::Lever::curvature_radius(section.least())","            geom_core::Lever::curvature_radius(if @(20) { section.semi_u().max(section.semi_v()) } else { section.least() })")
sub(el,"curvature_radius(section.least())","curvature_radius(if @(21) { section.semi_u().max(section.semi_v()) } else { section.least() })")
sub(co,"form.with_slack(slack)","form.with_slack(if @(22) { T::zero() } else { slack })")
sub(ru,"(oval.shrunk_vec(u), oval.shrunk(v), oval.shrunk(turn))","(oval.shrunk_vec(u), oval.shrunk(v), if @(23) { turn } else { oval.shrunk(turn) })")
sub(ru,"twice.select_le_zero(T::zero() - reach, reach)","twice.select_le_zero(if @(24) { reach } else { T::zero() - reach }, reach)")
sub(ru,"let [v, turn] = [v, turn].map(|x| oval.shrunk(x));","let [v, turn] = [v, turn].map(|x| oval.shrunk(x)); let turn = if @(25) { turn.plus(turn) } else { turn };")
sub(ru,"two * u.dot(ddv))\n            }\n            None","if @(26) { T::zero() } else { two * u.dot(ddv) })\n            }\n            None")
sub(ru,"FormKind::Cylinder(r) | FormKind::Elliptic(Oval { least: r, .. }) => {\n                let (delta, _)","FormKind::Cylinder(r) | FormKind::Elliptic(Oval { least: r, .. }) => {\n                let r = if @(27) { match self.partner.kind { FormKind::Elliptic(o) => o.semi.0.max(o.semi.1), _ => r } } else { r };\n                let (delta, _)")
sub(co,"        | Surface::EllipticCylinder { frame, .. }\n        | Surface::Cone { frame, .. } => Some(*frame),","        | Surface::Cone { frame, .. } => Some(*frame),\n        Surface::EllipticCylinder { frame, .. } => if @(28) { None } else { Some(*frame) },")
sub(ru,"twice.abs(), slope2, self.least)","if @(29) { twice.abs() * T::from_f64(4.0) } else { twice.abs() }, slope2, self.least)")
# F
sub(ru,"            return Step::Stop(Uncovered::Missed([lo, hi]));","            return Step::Stop(if @(40) { Uncovered::Short([lo, hi]) } else { Uncovered::Missed([lo, hi]) });")
sub(ru,"        partner,\n        geom::Surface::Sphere { frame, radius: r }\n            if ","        partner,\n        geom::Surface::Sphere { frame, radius: r }\n            if !@(41) && ")
sub(ru,"let (first, other) = if breadth(b) < breadth(a) {","let (first, other) = if !@(42) && breadth(b) < breadth(a) {")
sub(ru,"            Err(Uncovered::Short(_)) => Err(Uncovered::Short(at)),","            Err(Uncovered::Short(_)) => Err(Uncovered::Short(at)),\n            Err(Uncovered::Missed(_)) if @(43) => Err(Uncovered::Short(at)),")
sub(ss,"    let (branches, tubes) = march_seeds(a, b, seeds, &exit, domain, tol, band)?;\n    // DESIGN's error taxonomy, row 5: a re-derivation, so it runs only","    let seeds = if @(44) && seeds.len() > 1 { &seeds[1..] } else { seeds };\n    let (branches, tubes) = march_seeds(a, b, seeds, &exit, domain, tol, band)?;\n    // DESIGN's error taxonomy, row 5: a re-derivation, so it runs only")
# probe
p=R+g+'pair_section.rs'; s=open(p).read()
a="    /// **The coverage keeps its calibrated headroom** (the row-5"
assert s.count(a)==1
s=s.replace(a,open(os.path.dirname(os.path.abspath(__file__))+'/wiring_probe.rs').read()+"\n"+a); open(p,'w').write(s)
