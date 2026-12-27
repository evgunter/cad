# Switchable mutants, W5_MUT=<n>; applied to the worktree, never committed as source.
import re,sys,os
R=os.path.expanduser(sys.argv[1] if len(sys.argv)>1 else '~/.local/share/cad-work/ovoid/rev-w5/crates/')
BAD=[]
def sub(f,a,b,n=1):
    s=open(R+f).read()
    if s.count(a)!=n: BAD.append((f,a[:70],s.count(a))); return
    assert s.count(a)>=1,(f,a,s.count(a)); assert n==0 or s.count(a)==n,(f,a,s.count(a))
    open(R+f,'w').write(s.replace(a,b))
W='geom_core::w5_mut(%d)'
s=open(R+'geom-core/src/lib.rs').read()
s+='''
#[doc(hidden)]
#[allow(missing_docs)]
pub fn w5_mut(n: u32) -> bool {
    static ON: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("W5_MUT").ok().and_then(|x| x.parse().ok())) == Some(n)
}
'''
open(R+'geom-core/src/lib.rs','w').write(s)

M=lambda n,mut,ok:'if geom_core::w5_mut(%d) { %s } else { %s }'%(n,mut,ok)
sub('geom/src/cover/carrier.rs','Surface::Spheroid { radii, .. } => Some(radii.greatest()),','Surface::Spheroid { radii, .. } => Some('+M(1,'radii.least()','radii.greatest()')+'),')
sub('topo/src/clearance.rs','Surface::Spheroid { radii, .. } => outset *','Surface::Spheroid { radii, .. } if !geom_core::w5_mut(2) => outset *')
sub('topo/src/clearance.rs','matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. })\n}','matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. }) && !(geom_core::w5_mut(3) && matches!(surface, Surface::Spheroid { .. }))\n}')
sub('topo/src/injective.rs','if !matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. })\n','if !matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. }) || (geom_core::w5_mut(4) && matches!(surface, Surface::Spheroid { .. }))\n')
sub('topo/src/cover.rs','u: Some(radii.least()),\n                v: Some(radii.least()),','u: Some('+M(5,'radii.greatest()','radii.least()')+'),\n                v: Some('+M(5,'radii.greatest()','radii.least()')+'),')
sub('topo/src/cover.rs','Surface::Spheroid { radii, .. } => Some(radii.least()),','Surface::Spheroid { radii, .. } => Some('+M(7,'radii.greatest()','radii.least()')+'),')
sub('geom-brep/src/curvature_arm.rs','let (a, b) = (spheroid_radius(radii, lo), spheroid_radius(radii, hi));','let (a, b) = (spheroid_radius(radii, '+M(8,'hi','lo')+'), spheroid_radius(radii, '+M(9,'lo','hi')+'));')
sub('geom-brep/src/edge_wedge.rs','Some((length + T::pi() * slack) / radius)','Some('+M(10,'length / radii.greatest()','(length + T::pi() * slack) / radius')+')')
sub('geom-brep/src/implicit.rs','=> radii.least_curvature_radius(),','=> '+M(11,'radii.least()','radii.least_curvature_radius()')+',')
sub('geom-brep/src/implicit.rs','(d.dot(along) - T::from_f64(2.0) * d.dot(n) * along.dot(n)) / len','('+M(12,'d.dot(d)','d.dot(along) - T::from_f64(2.0) * d.dot(n) * along.dot(n)')+') / len')
sub('topo/src/face_normal.rs','let off = Margin::of(to_spheroid(frame, radii, p));','let off = Margin::of('+M(13,'T::zero()','to_spheroid(frame, radii, p)')+');')
sub('geom-brep/src/pcurve_cache/projected.rs','(s + equatorial) * S::one().max(squash)','(s + equatorial) * '+M(14,'S::one()','S::one().max(squash)'))
sub('topo/src/census/off_surface.rs','return Some(frame.origin() + (q - frame.origin()) / out);','return Some('+M(15,'q','frame.origin() + (q - frame.origin()) / out')+');')
sub('geom-brep/src/contact.rs','&height.scaled(ratio.powi(2))','&height.scaled('+M(16,'ratio','ratio.powi(2)')+')')
sub('geom-brep/src/pcurve_cache.rs','Surface::Spheroid { frame, radii } => geom::cover::to_spheroid(frame, radii, p),','Surface::Spheroid { frame, radii } => '+M(20,'crate::implicit::implicit_residual(surface, p).abs()','geom::cover::to_spheroid(frame, radii, p)')+',')
sub('geom-brep/src/pcurve_cache.rs','Surface::Spheroid { radii, .. } => radii.equatorial_radius(),','Surface::Spheroid { radii, .. } => '+M(21,'radii.least()',M(22,'radii.greatest()','radii.equatorial_radius()'))+',')
sub('topo/src/solid_contain.rs','Self::Spheroid { frame, radii } => to_spheroid(frame, radii, q),','Self::Spheroid { frame, radii } => { let (h, r) = ((q - frame.origin()).dot(frame.axis()), (q - frame.origin()).norm_squared()); '+M(23,'geom::cover::off_spheroid(radii, r - h.powi(2), h)','to_spheroid(frame, radii, q)')+' }')
sub('topo/src/solid_contain.rs','        | SurfaceKind::Spheroid\n        | SurfaceKind::Torus\n        | SurfaceKind::Nurbs\n        | SurfaceKind::Approx => true,','        | SurfaceKind::Torus\n        | SurfaceKind::Nurbs\n        | SurfaceKind::Approx => true,\n        SurfaceKind::Spheroid => true,')
R1='geom-brep/src/curve_face/line_quadric.rs'
sub(R1,'let image = (onto.offset(line.origin), onto.vector(line.dir.get()));','let image = (onto.offset(line.origin), '+M(24,'line.dir.get()','onto.vector(line.dir.get())')+');')
sub(R1,'    ball_roots(image, onto.radius(), band)','    if geom_core::w5_mut(25) { return ball_roots((line.origin - frame.origin(), line.dir.get()), radii.equatorial_radius(), band); }\n    if geom_core::w5_mut(26) { return match ball_roots(image, onto.radius(), band) { Err(_) => Ok(WallRoots::Miss), r => r }; }\n    ball_roots(image, onto.radius(), band)')
sub('topo/src/solid_contain.rs','Ok(WallRoots::Tangent)','Ok(WallRoots::Tangent)',99) if 0 else None
P='topo/src/spheroid_region.rs'
sub(P,'        if let Some(inside) = self.beside_an_edge(p, band) {','        if let (false, Some(inside)) = (geom_core::w5_mut(27), self.beside_an_edge(p, band)) {')
sub(P,'            None => self.image_on_an_edge(q, band),','            None if geom_core::w5_mut(28) => Ok(None),\n            None => self.image_on_an_edge(q, band),')
sub(P,'            if !alone {','            if !alone && !geom_core::w5_mut(29) {')
sub(P,'let off = two * d.powi(2) / bend;','let off = '+M(30,'T::zero()','two * d.powi(2) / bend')+';')
sub(P,'if edge.slit {','if edge.slit && !geom_core::w5_mut(31) {')
sub(P,'Some(self.onto.point_back(self.image.aim()?))','{ let q = self.image.aim()?; Some('+M(32,'q','self.onto.point_back(q)')+') }')
sub(P,'if !positive(bend - d * T::from_f64(4.0)) {','if !geom_core::w5_mut(33) && !positive(bend - d * T::from_f64(4.0)) {')
C='geom/src/cover/carrier.rs'
sub(C,'    off_spheroid(radii, rho_sq, h).max(scaled)','    if geom_core::w5_mut(34) { return off_spheroid(radii, rho_sq, h); }\n    if geom_core::w5_mut(35) { return scaled; }\n    if geom_core::w5_mut(36) { return off_spheroid(radii, rho_sq, h).max((scale - one).abs() * radii.greatest()); }\n    off_spheroid(radii, rho_sq, h).max(scaled)')
sub(C,'.sqrt() + deep / least).max(one / greatest);','.sqrt() + deep / least).max('+M(37,'T::zero()','one / greatest')+');')
sub(C,'(least_out - scale.min(landed)).select_le_zero(foot, coarse)',M(38,'foot',M(39,'coarse','(least_out - scale.min(landed)).select_le_zero(foot, coarse)')))
sub(C,'let floor = (least_out / radii.greatest()).powi(2);','let floor = '+M(40,'T::zero()','(least_out / radii.greatest()).powi(2)')+';')
sub(C,'let ball = inward * least;','let ball = inward * '+M(41,'greatest','least')+';')
sub(C,'let radius = radii.least_curvature_radius();','let radius = '+M(42,'least','radii.least_curvature_radius()')+';')
sub(C,'(T::zero() - inward / slope).max(ball).max(rolled)','{ let q = (T::zero() - inward / slope).max(ball); '+M(43,'q','q.max(rolled)')+' }')
sub('topo/src/cover.rs','let point = off * (a * (a / reach)) + axis * (c * (c * up / reach));','let point = if geom_core::w5_mut(6) { let r = (off.norm_squared() / a.powi(2) + (up / c).powi(2)).sqrt(); e / r } else { off * (a * (a / reach)) + axis * (c * (c * up / reach)) };')
print('applied; not matched:'); [print(' ',b) for b in BAD]
