import os
R=os.path.expanduser('~/.local/share/cad-work/review-b/crates/')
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
g='geom-brep/src/'; cy=g+'pair_section/cylinders.rs'; ru=g+'pair_section/ruling.rs'
sub(cy,"            Self::Oval(_, section) => section.greatest(),","            Self::Oval(_, section) => if @(1) { section.least() } else { section.greatest() },")
sub(cy,"across(s2, up - gap)","across(s2, if @(2) { up } else { up - gap })")
sub(cy,"            Self::Oval(_, section) => section.least(),","            Self::Oval(_, section) => if @(4) { section.greatest() } else { section.least() },")
sub(ru,"                cell.sin.scale(T::zero() - p).plus(cell.cos.scale(q))","                cell.sin.scale(if @(19) { p } else { T::zero() - p }).plus(cell.cos.scale(q))")
sub(ru,"section.semi_u(), section.semi_v()].map(|s| Interval::one()","if @(12) { section.semi_v() } else { section.semi_u() }, section.semi_v()].map(|s| Interval::one()")
sub(ru,"let (semi_u, semi_v) = (lift(section.semi_u()), lift(section.semi_v()));","let (semi_u, semi_v) = if @(11) { (lift(section.semi_v()), lift(section.semi_u())) } else { (lift(section.semi_u()), lift(section.semi_v())) };")
en=g+'ssi/enclose.rs'
sub(en,"        Surface::EllipticCylinder { section, .. } => {\n            value * ","        Surface::EllipticCylinder { section, .. } if !@(5) => {\n            value * ")
je=g+'ssi/jet.rs'
sub(je,"let q3 = (p[3] - q0 * d[3] - q1 * d[2] - q2 * d[1]) / d[0];","let q3 = (p[3] - q0 * d[3] - q1 * d[2] - if @(7) { 0.0 } else { q2 * d[1] }) / d[0];")
sub(je,"            g.over(gx.mul(gx).add(gy.mul(gy)).sqrt())","            if @(6) { return g; }\n            g.over(gx.mul(gx).add(gy.mul(gy)).sqrt())")
cd=g+'conic_distance.rs'
sub(cd,"return self.a1 + T::integer(16) * self.a2;","return self.a1 + T::integer(if @(8) { 1 } else { 16 }) * self.a2;")
sub(cd,"        let two = T::from_f64(2.0);\n        let form = (x.norm_squared()","        if @(10) { return T::one(); }\n        let w = if @(9) { T::zero() } else { w };\n        let two = T::from_f64(2.0);\n        let form = (x.norm_squared()")
sub('topo/src/boolean/join.rs',"            geom::Surface::Cylinder { .. } | geom::Surface::EllipticCylinder { .. }\n        )\n    };\n    if !(wall(a) && wall(b))","            geom::Surface::Cylinder { .. } | geom::Surface::EllipticCylinder { .. }\n        ) && !(@(13) && matches!(keyed_surface(body, f).1, geom::Surface::EllipticCylinder { .. }))\n    };\n    if !(wall(a) && wall(b))")
sub('topo/src/chord_join.rs',"            Some(wall) => arc?.shrunk(&wall, band),","            Some(_) if @(15) => arc,\n            Some(wall) => arc?.shrunk(&wall, band),")
sub(g+'elliptic_wall.rs',"past.select_le_zero(dx * n + dy * m, signed(floor))","past.select_le_zero(dx * n + dy * m, signed(if @(16) { far } else { floor }))")
ce=g+'curve_face/conic_elliptic.rs'
sub(ce,"        let reach = elliptic_reach(off.max(T::zero()), slope.max(T::zero()), self.least);","        let reach = if @(17) { off } else { elliptic_reach(off.max(T::zero()), slope.max(T::zero()), self.least) };")
sub(ce,"    undecided.map_or(Ok(super::pose::ladder()), |gap| {","    undecided.filter(|_| !@(22)).map_or(Ok(super::pose::ladder()), |gap| {")
sub(g+'elliptic_wall.rs',"            (x / a).powi(2) + (y / b).powi(2),\n            a.min(b),","            (x / a).powi(2) + (y / b).powi(2),\n            if @(20) { a.max(b) } else { a.min(b) },")
# B
sub(g+'pcurve_cache/projected.rs',"let missed = stretch.map_or(missed, |stretch| missed * stretch);","let missed = stretch.filter(|_| !@(31)).map_or(missed, |stretch| missed * stretch);")
sub(g+'curve_face/composite/walk.rs',"} => (rho + round) * (round / a.min(b)),","} => (rho + round) * if @(32) { T::one() } else { round / a.min(b) },")
sub(g+'curve_face/end_root.rs',"matches!(meters, Meters::Spindle { .. } | Meters::Elliptic { .. })","matches!(meters, Meters::Spindle { .. }) || matches!(meters, Meters::Elliptic { .. }) && !@(33)")
sub(g+'props/elliptic.rs',"let sense = if e.forward { T::one() }","let sense = if e.forward || (@(34) && matches!(image, Pcurve::Projected(_))) { T::one() }")
sub(g+'pcurve_cache/projected.rs',"        .map_or_else(\n            || lane_of(carrier, surface),","        .filter(|_| !@(35)).map_or_else(\n            || lane_of(carrier, surface),")
sub(g+'pcurve_cache.rs',"Meters::Elliptic { semi, .. } => k.variant(6, &semi),","Meters::Elliptic { semi, .. } => if @(36) { k.variant(6, &[semi[0]]) } else { k.variant(6, &semi) },")
sub('topo/src/ruled_region.rs',"        let placed = match &self.stretched {\n            None => placed,","        let placed = match &self.stretched {\n            None => placed,\n            Some(_) if @(37) => placed,")
sub('topo/src/boolean/join.rs',"None if matches!(surface(), geom::Surface::EllipticCylinder { .. }) => {","None if !@(38) && matches!(surface(), geom::Surface::EllipticCylinder { .. }) => {")
sub(g+'props/elliptic.rs',"if e.carrier.conic().is_none() && !matches!","if !@(39) && e.carrier.conic().is_none() && !matches!")
