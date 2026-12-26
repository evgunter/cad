# Switchable mutants, W5_MUT=<n>; applied to the worktree, never committed as source.
import re,sys,os
R=os.path.expanduser('~/.local/share/cad-work/ovoid/rev-w5/crates/')
def sub(f,a,b,n=1):
    s=open(R+f).read(); assert s.count(a)>=1,(f,a,s.count(a)); assert n==0 or s.count(a)==n,(f,a,s.count(a))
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
# 1 the frontier's lever at the lesser radius
sub('topo/src/clearance.rs','Surface::Spheroid { radii, .. } => radii.greatest(),\n        _ => return false','Surface::Spheroid { radii, .. } => if geom_core::w5_mut(1) { radii.least() } else { radii.greatest() },\n        _ => return false')
# 2 the caps' outset not stretched
sub('topo/src/clearance.rs','Surface::Spheroid { radii, .. } => outset *','Surface::Spheroid { radii, .. } if !geom_core::w5_mut(2) => outset *')
# 3 no globe reading of a spheroid
sub('topo/src/clearance.rs','matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. })\n}','matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. }) && !(geom_core::w5_mut(3) && matches!(surface, Surface::Spheroid { .. }))\n}')
# 4 the pole slivers off a spheroid
sub('topo/src/injective.rs','if !matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. })\n','if !matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. }) || (geom_core::w5_mut(4) && matches!(surface, Surface::Spheroid { .. }))\n')
# 5 the channels at the greater radius
sub('topo/src/cover.rs','u: Some(radii.least()),\n                v: Some(radii.least()),','u: Some(if geom_core::w5_mut(5) { radii.greatest() } else { radii.least() }),\n                v: Some(if geom_core::w5_mut(5) { radii.greatest() } else { radii.least() }),')
# 6 a spheroid's crest at the ray to e
sub('topo/src/cover.rs','let point = off * (a * (a / reach)) + axis * (c * (c * up / reach));','let point = if geom_core::w5_mut(6) { let r = (off.norm_squared() / a.powi(2) + (up / c).powi(2)).sqrt(); e / r } else { off * (a * (a / reach)) + axis * (c * (c * up / reach)) };')
# 7 caps' minor at the greater radius
sub('topo/src/cover.rs','Surface::Spheroid { radii, .. } => radii.least(),\n        Surface::Torus','Surface::Spheroid { radii, .. } => if geom_core::w5_mut(7) { radii.greatest() } else { radii.least() },\n        Surface::Torus')
# 8 the arm along a run at one end alone
sub('geom-brep/src/curvature_arm.rs','let (a, b) = (spheroid_radius(radii, lo), spheroid_radius(radii, hi));','let (a, b) = (spheroid_radius(radii, if geom_core::w5_mut(8) { hi } else { lo }), spheroid_radius(radii, hi));')
# 9 the pointwise arm at the greater principal radius
sub('geom-brep/src/curvature_arm.rs','q.sqrt() * q.min(a2) / (a * c)','q.sqrt() * (if geom_core::w5_mut(9) { q.max(a2) } else { q.min(a2) }) / (a * c)')
# 10 the turn of a spheroid's normal without the slack
sub('geom-brep/src/edge_wedge.rs','Some((length + T::pi() * slack) / radius)','Some(if geom_core::w5_mut(10) { length / radii.greatest() } else { (length + T::pi() * slack) / radius })')
# 11 the least bend at m
sub('geom-brep/src/implicit.rs','radii.least().powi(2) / radii.greatest()\n        }','if geom_core::w5_mut(11) { radii.greatest() } else { radii.least().powi(2) / radii.greatest() }\n        }')
# 12 the hessian without its normal part
sub('geom-brep/src/implicit.rs','(d.dot(along) - T::from_f64(2.0) * d.dot(n) * along.dot(n)) / len','(if geom_core::w5_mut(12) { d.dot(d) } else { d.dot(along) - T::from_f64(2.0) * d.dot(n) * along.dot(n) }) / len')
# 13 a normal read anywhere off the face
sub('topo/src/face_normal.rs','match decide(FaceNormalRead::OnChart, off, band) {\n                Ok(Sign::Zero) => Ok(Ok(geom_brep::implicit_outward_normal(\n                    surface,\n                    f.sense(),\n                    p,\n                ))),\n                Ok(Sign::Positive | Sign::Negative) => Err(NormalAtError::OffSurface),\n                Err(diag) => Err(NormalAtError::Escalated {\n                    decision: NormalDecision::OnSurface,\n                    diag: diag.erased(),\n                }),\n            }\n        }\n        geom::Surface::Cone','match decide(FaceNormalRead::OnChart, off, band) {\n                _ if geom_core::w5_mut(13) => Ok(Ok(geom_brep::implicit_outward_normal(surface, f.sense(), p))),\n                Ok(Sign::Zero) => Ok(Ok(geom_brep::implicit_outward_normal(\n                    surface,\n                    f.sense(),\n                    p,\n                ))),\n                Ok(Sign::Positive | Sign::Negative) => Err(NormalAtError::OffSurface),\n                Err(diag) => Err(NormalAtError::Escalated {\n                    decision: NormalDecision::OnSurface,\n                    diag: diag.erased(),\n                }),\n            }\n        }\n        geom::Surface::Cone')
# 14 the rows' meters: divisor without the greatest stretch
sub('geom-brep/src/pcurve_cache/projected.rs','* (equatorial.max(polar) / equatorial)','* (if geom_core::w5_mut(14) { equatorial / equatorial } else { equatorial.max(polar) / equatorial })')
# 15 a point put on the spheroid for the off-surface reader: left where it is
sub('topo/src/census/off_surface.rs','return Some(frame.origin() + (q - frame.origin()) / out);','return Some(if geom_core::w5_mut(15) { q } else { frame.origin() + (q - frame.origin()) / out });')
# 16 the contact field: height not scaled
sub('geom-brep/src/contact.rs','&height.scaled(ratio.powi(2))','&height.scaled(if geom_core::w5_mut(16) { ratio } else { ratio.powi(2) })')
# 17 the general image of an aslant edge is let through
# 18 the shrink's two factors both the lesser over the greater
sub('topo/src/spheroid_region.rs','across: least / radii.equatorial_radius(),','across: if geom_core::w5_mut(18) { least / radii.polar_radius() } else { least / radii.equatorial_radius() },')
# 19 the wedge's sense at a spheroid's wall
print('ok')
