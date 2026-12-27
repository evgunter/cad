import re
R='/root/.local/share/cad-work/review-three/cad/crates/'
def sub(p,a,b,n=1):
    s=open(R+p).read(); assert s.count(a)==n,(p,a,s.count(a)); open(R+p,'w').write(s.replace(a,b))
FN='''
/// Review mutant switch.
#[doc(hidden)]
#[must_use]
#[allow(clippy::disallowed_methods, missing_docs)]
pub fn mutant(which: &str) -> bool {
    std::env::var("MUT").is_ok_and(|m| m == which)
}
'''
for c in ('editor-core','sweep'):
    p=c+'/src/lib.rs'; s=open(R+p).read(); open(R+p,'w').write(s+FN)
P='editor-core/src/eval/wire/pose.rs'
sub(P,'value: PoseValue::axis_through(plane.to_world(at), plane.normal()),','value: PoseValue::axis_through(plane.to_world(if crate::mutant("A1") { Point2::new(T::zero(), T::zero()) } else { at }), plane.normal()),')
sub(P,'super::turned_axis(doc, line, results, &vals)?;','super::turned_axis(doc, line, results, &vals)?;\n    let dir = if crate::mutant("A2") && matches!(node, Node::Sweep { .. }) { geom_core::Vec2::new(T::zero() - dir.x, T::zero() - dir.y) } else { dir };')
sub(P,'frame.map_or(Frame::Own, |d| d.frame().clone()),','if crate::mutant("A9") && matches!(node, Node::Sweep { .. }) { Frame::Own } else { frame.map_or(Frame::Own, |d| d.frame().clone()) },')
S='editor-core/src/coincide/stated.rs'
sub(S,'''    let about = match name.path.as_slice() {''','''    let about = match name.path.as_slice() {
        [RoleSeg::Lateral(_)] if crate::mutant("A3") => false,
        [RoleSeg::Lateral(_), RoleSeg::SubArc(_)] if crate::mutant("A6") => false,
        [RoleSeg::Cap(_)] if crate::mutant("A4") => true,''')
sub(S,'if !about || in_a_part(doc, &cell) {','if !about || (in_a_part(doc, &cell) && !crate::mutant("A5")) {')
sub(S,'''            origin: Origin::Pose(axis, None),
            maps: cell.maps,''','''            origin: Origin::Pose(axis, None),
            maps: if crate::mutant("A7") { Vec::new() } else { cell.maps },''')
D='editor-core/src/eval/wire/reads.rs'
sub(D,'Some(node) if read.port == 1 && node.axis_section().is_some() => (','Some(node) if read.port == 1 && node.axis_section().is_some() && !(crate::mutant("A8") && matches!(node, Node::Sweep { .. })) => (')
W='sweep/src/screw.rs'
sub(W,'ScrewExtent::Length(length) => (length, ScrewSweepError::NoLength),','''ScrewExtent::Length(length) if crate::mutant("L1") => (pitch * (length / pitch), ScrewSweepError::NoLength),
        ScrewExtent::Length(length) if crate::mutant("L3") => (length, ScrewSweepError::NoRise),
        ScrewExtent::Length(length) if crate::mutant("L5") => (length.abs(), ScrewSweepError::NoLength),
        ScrewExtent::Length(length) if crate::mutant("L6") => (length * T::from_f64(1.0 + 1e-6), ScrewSweepError::NoLength),
        ScrewExtent::Length(length) => (length, ScrewSweepError::NoLength),''')
K='editor-core/src/eval/mod.rs'
sub(K,'ScrewExtent::Length(_) => 1,','ScrewExtent::Length(_) => if crate::mutant("L2") { 0 } else { 1 },')
sub(K,'P::Diameter { .. } => 6,','P::Diameter { .. } => if crate::mutant("D4") { 0 } else { 6 },')
M='editor-core/src/eval/measure.rs'
sub(M,'Some(radius) => finite(radius + radius),','Some(radius) => finite(if crate::mutant("D1") { radius } else { radius + radius }),')
sub(M,'''            Ok(Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. }) => {
                Some(radius.get())''','''            Ok(Surface::Sphere { .. }) if crate::mutant("D2") => None,
            Ok(Surface::Torus { ring, .. }) if crate::mutant("D6") => Some(ring.minor_radius()),
            Ok(Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. }) => {
                Some(radius.get())''')
sub(M,'Some(Curve3::Circle(circle)) => Some(circle.radius()),','Some(Curve3::Circle(circle)) if !crate::mutant("D3") => Some(circle.radius()),')

N='editor-core/src/node.rs'
sub(N,"""            } => vec![BODY, AXIS, SPACE],""","""            } => if crate::mutant("A0") && matches!(self, Self::Sweep { .. }) { vec![BODY, SPACE] } else { vec![BODY, AXIS, SPACE] },""")
