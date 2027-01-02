"""Plant every mutant behind F3_MUT=<number>, in the tree named. Inert unset."""
import sys
T=sys.argv[1]
def sub(f,a,b):
    p=f"{T}/{f}"; s=open(p).read(); assert s.count(a)==1,(f,a,s.count(a)); open(p,"w").write(s.replace(a,b))
sub("crates/geom-core/src/lib.rs","pub mod decision;","pub mod decision;\n/// A reviewer's planted mutant.\n#[must_use]\npub fn f3_mut(k: u32) -> bool {\n    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();\n    *M.get_or_init(|| std::env::var(\"F3_MUT\").ok().and_then(|s| s.parse().ok()).unwrap_or(0)) == k\n}")
M="geom_core::f3_mut"
C="crates/geom-brep/src/conic_bend.rs"
# 1: the turn not held to a half; 2: no residue at the far point; 3: the reach's sine not held at a quarter
sub(C,"let turned = span.min(T::pi());",f"let turned = if {M}(1) {{ span }} else {{ span.min(T::pi()) }};")
sub(C,"along: (speed * turned.sin().abs() + slid).min(longest),",f"along: if {M}(2) {{ T::zero() }} else {{ (speed * turned.sin().abs() + slid).min(longest) }},")
sub(C,"reach: (speed * turned.min(quarter).sin() + slid).min(longest),",f"reach: (speed * if {M}(3) {{ turned.sin() }} else {{ turned.min(quarter).sin() }} + slid).min(longest),")
# 4: the slide of the second derivative left out; 5: the rise doubled; 6: the side read by the curvature alone
sub(C,"let slid = (deriv2.dot(deriv) / speed).abs() * versed;",f"let slid = if {M}(4) {{ T::zero() }} else {{ (deriv2.dot(deriv) / speed).abs() * versed }};")
sub(C,"rise: curvature.norm() * speed.powi(2) * versed,",f"rise: curvature.norm() * speed.powi(2) * versed * T::from_f64(if {M}(5) {{ 2.0 }} else {{ 1.0 }}),")
sub(C,"    crate::dihedral::decide_positive(\n        ConicBendRead::Bend,",f"    if {M}(6) {{\n        return Ok(match crate::dihedral::decide_nonzero(ConicBendRead::Side, Margin::of(normal_part), band)? {{ NonzeroSign::Negative => EntersMaterial::Enters, NonzeroSign::Positive => EntersMaterial::Exits }});\n    }}\n    crate::dihedral::decide_positive(\n        ConicBendRead::Bend,")
A="crates/geom-brep/src/curvature_arm.rs"
# 7: the point's own radius charged; 8, 9: one side of the parallels; 10: the radius for any slope
sub(A,"self.radius().max(inner.min(outer))",f"if {M}(7) {{ own }} else if {M}(8) {{ inner }} else if {M}(9) {{ outer }} else if {M}(10) {{ self.radius() }} else {{ self.radius().max(inner.min(outer)) }}")
D="crates/geom-brep/src/curve_face/carrier_distance.rs"
# 11: no departure off a spheroid
sub(D,"if reach(surface).is_none() && surface.kind() != geom::SurfaceKind::Spheroid {",f"if reach(surface).is_none() && ({M}(11) || surface.kind() != geom::SurfaceKind::Spheroid) {{")
P="crates/topo/src/census/point.rs"
# 14: the support's radii swapped; 15: the touch's point along the normal; 16: no lean; 17: the cap a sphere's; 18: kappa off the greatest radius
sub(P,"self.stretched(axis, radii, 1).norm() / self.d,",f"if {M}(14) {{ radii.least() }} else {{ self.stretched(axis, radii, 1).norm() / self.d }},")
sub(P,"self.c + self.stretched(axis, radii, 2) / (self.d * self.reach())",f"if {M}(15) {{ self.c + self.w * (self.reach() / self.d) }} else {{ self.c + self.stretched(axis, radii, 2) / (self.d * self.reach()) }}")
sub(P,"(widest.powi(2) / h, Some(off.norm() / h))",f"(if {M}(17) {{ radii.least() }} else {{ widest.powi(2) / h }}, if {M}(16) {{ None }} else {{ Some(off.norm() / h) }})")
sub(P,"Ball::Spheroid { radii, .. } => radii.least(),",f"Ball::Spheroid {{ radii, .. }} => if {M}(18) {{ radii.greatest() }} else {{ radii.least() }},")
