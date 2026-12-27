"""Second-round mutants, switched by H7_MUT. Run at the worktree's root."""
import re
def sub(path, old, new, n=1):
    s = open(path).read()
    assert s.count(old) >= 1, (path, old[:70])
    assert n == 0 or s.count(old) == n, (path, old[:70], s.count(old))
    open(path, 'w').write(s.replace(old, new))
GB='crates/geom-brep/src/'
s=open('crates/geom/src/lib.rs').read()
open('crates/geom/src/lib.rs','w').write(s+'''
/// Review mutants (h7): whether mutant `n` is on (`H7_MUT`).
pub fn h7(n: u32) -> bool {
    static ON: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("H7_MUT").ok().and_then(|x| x.parse().ok())) == Some(n)
}
''')
P=GB+'curve_face/pose.rs'
# old survivors
sub(P,'    let (at, value, bend) = (\n        (T::zero() - b) / a + centred.shift,\n        (c - b.powi(2) / a) / two_r,\n        a / radius,\n',
 '    let (at, value, bend) = (\n        (T::zero() - b) / a + centred.shift,\n        if geom::h7(19) { T::zero() } else { (c - b.powi(2) / a) / two_r },\n        if geom::h7(18) { a / two_r } else { a / radius },\n')
sub(GB+'pair_section/conic_pairs.rs','lever: crate::curvature_arm::least_spheroid_arm(pose.radii)',
 'lever: if geom::h7(22) { geom_core::Lever::curvature_radius(pose.radii.greatest().powi(2) / pose.radii.least()) } else { crate::curvature_arm::least_spheroid_arm(pose.radii) }')
sub('crates/topo/src/splitting/neighborhood.rs','SectorCarrier::Spheroid => geom::SurfaceKind::Spheroid,',
 'SectorCarrier::Spheroid => if geom::h7(23) { geom::SurfaceKind::Sphere } else { geom::SurfaceKind::Spheroid },')
sub('crates/geom/src/surfaces/spheroid.rs','        let way = line.dir.get();\n','        let way = line.dir.get();\n        if crate::h7(24) { return (self.offset(line.origin), self.vector(way)); }\n')
sub(GB+'curve_face/line_quadric.rs','ball_roots(onto.line(line), onto.radius(), band)',
 'ball_roots(if geom::h7(25) { (onto.offset(line.origin), onto.vector(line.dir.get())) } else { onto.line(line) }, onto.radius(), band)')
I=GB+'intersect.rs'
sub(I,'Margin::of(across.norm() * bend)','Margin::of(across.norm() * bend * T::from_f64(if geom::h7(26) { 0.11 } else if geom::h7(27) { 1.1 } else { 1.0 }))')
sub(I,'let bend = (level.powi(2) + (d * (a / c).powi(2)).powi(2)).sqrt();',
 'let bend = if geom::h7(40) { level } else if geom::h7(41) { (level.powi(2) + (d * (a / c)).powi(2)).sqrt() } else if geom::h7(42) { a.powi(2) / c } else if geom::h7(43) { d.abs() * (a / c).powi(2) } else { (level.powi(2) + (d * (a / c).powi(2)).powi(2)).sqrt() };')
sub(GB+'pcurve_cache.rs','Margin::over_lever(orient, a_r.norm())','Margin::over_lever(orient, if geom::h7(30) { radius } else { a_r.norm() })')
C=GB+'curve_face/carrier_distance.rs'
sub(C,'let falls = |rate: T, by: T| (rate * by).min(zero);','let falls = |rate: T, by: T| if geom::h7(37) { rate * by } else { (rate * by).min(zero) };')
sub(C,'let nearest = vertex.max(lo).min(hi);','let nearest = if geom::h7(33) { (lo + hi) * T::from_f64(0.5) } else if geom::h7(45) { vertex } else { vertex.max(lo).min(hi) };')
sub(C,'let at_root = if root == Root::Held { zero } else { at_root };','let at_root = if root == Root::Held && !geom::h7(36) { zero } else { at_root };')
sub(C,'let at_ends = higher(to_end.max(zero)).min(higher(to_end.min(zero)));',
 'let at_ends = if geom::h7(34) { higher(to_end.max(zero)) } else if geom::h7(35) { higher(to_end.min(zero)) } else if geom::h7(46) { higher(to_end.max(zero)).max(higher(to_end.min(zero))) } else { higher(to_end.max(zero)).min(higher(to_end.min(zero))) };')
sub(C,'if holds(at_nearest) || holds(at_ends) {\n            return as_the_ends(open);\n        }\n        match run_point(least',
 'if holds(at_nearest) && !geom::h7(31) || holds(at_ends) && !geom::h7(32) {\n            return as_the_ends(open);\n        }\n        match run_point(least')
sub(C,'(dist, (p - foot).dot(normal), line.dir.get().dot(normal))','(dist, if geom::h7(38) { zero0(dist) } else { (p - foot).dot(normal) }, line.dir.get().dot(normal))')
s=open(C).read()
s=s.replace('/// A line against a spheroid.\n','fn zero0<T: Decide>(_: T) -> T { T::zero() }\n/// A line against a spheroid.\n',1)
open(C,'w').write(s)
