//! **A plane × cone pair is built on the section value in every pose**
//! (`geom_brep::pair_section`'s plane × cone arm, read over the
//! operation's region): the axis-normal circle and the tilted ellipse
//! are one whole loop each, winding about the cone; a plane through the
//! apex cutting the cone is the apex's node with four rays leaving it
//! where the region holds the apex, and two cut generators where it does
//! not; a plane through the apex tangent to the cone lists its generator
//! with no carrier under `pn_apex_section`'s tangency, and one clearing
//! the cone the apex alone; a parabola or a hyperbola lists each branch
//! with no carrier, so the carry refuses naming the conic. Every pose is
//! read with the cone about `z` through the origin and again moved to an
//! oblique axis and a moved apex, in both member orders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{
    CarryError, CarryRefusal, ClassCarrier, ComponentShape, ExtentBall, NoCarrier, OpenConic,
    PairPose, PairSection, PairSide, SectionComponent, SectionNode, SectionRead, SiteReading,
};
use geom_core::{NoLane, Point3, Vec3};

/// The cone's half-angle.
const ALPHA: f64 = 0.5;

/// **A rigid placement of the cone's base frame**: a turn by `angle`
/// about the unit `axis` through the origin, then a shift by `by`.
#[derive(Clone, Copy)]
struct Placed {
    axis: Vec3<f64>,
    angle: f64,
    by: Vec3<f64>,
}

impl Placed {
    /// The base frame itself.
    fn identity() -> Self {
        Self {
            axis: Vec3::unit_z(),
            angle: 0.0,
            by: Vec3::zero(),
        }
    }

    /// An oblique axis and a moved apex.
    fn moved() -> Self {
        Self {
            axis: Vec3::new(0.3, -0.5, 0.8).normalize(),
            angle: 0.9,
            by: Vec3::new(0.7, -1.3, 2.1),
        }
    }

    /// `v` turned (Rodrigues).
    fn vec(self, v: Vec3<f64>) -> Vec3<f64> {
        let (s, c) = self.angle.sin_cos();
        let k = self.axis;
        v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
    }

    /// `p` turned and shifted.
    fn point(self, p: Point3<f64>) -> Point3<f64> {
        Point3::origin() + self.vec(p - Point3::origin()) + self.by
    }
}

/// The cone of half-angle [`ALPHA`] about `z` with its apex at the
/// origin, placed.
fn cone(at: Placed) -> Surface<f64> {
    let axis = at.vec(Vec3::unit_z());
    Surface::Cone {
        frame: geom::Frame::new(at.point(Point3::origin()), axis, axis.orthonormal_basis().0),
        half_angle: geom::HalfAngle::fixture(ALPHA),
    }
}

/// The plane through `origin` with normal `normal`, in the cone's base
/// frame, placed.
fn plane(at: Placed, origin: [f64; 3], normal: Vec3<f64>) -> Surface<f64> {
    let normal = at.vec(normal.normalize());
    Surface::Plane {
        frame: geom::Frame::new(
            at.point(Point3::new(origin[0], origin[1], origin[2])),
            normal,
            normal.orthonormal_basis().0,
        ),
    }
}

/// The ball about `centre`, in the base frame, of radius `r`, placed.
fn ball(at: Placed, centre: [f64; 3], r: f64) -> ExtentBall<f64> {
    ExtentBall::fixture(at.point(Point3::new(centre[0], centre[1], centre[2])), r)
}

/// **How far `p` stands off the cone**, as the angle its ray from the
/// apex makes with the cone's half-angle, times its distance: zero on
/// either nappe.
fn off_cone(at: Placed, p: Point3<f64>) -> f64 {
    let (apex, axis) = (at.point(Point3::origin()), at.vec(Vec3::unit_z()));
    let d = p - apex;
    let r = d.norm();
    if r == 0.0 {
        return 0.0;
    }
    let along = axis.dot(d).abs() / r;
    r * (along.clamp(-1.0, 1.0).acos() - ALPHA).abs()
}

/// How far `p` stands off `plane`.
fn off_plane(plane: &Surface<f64>, p: Point3<f64>) -> f64 {
    let Surface::Plane { frame } = plane else {
        panic!("a plane")
    };
    (p - frame.origin()).dot(frame.axis().normalize()).abs()
}

/// What a pose lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Listed {
    /// One whole loop, a circle (`true`) or an ellipse.
    Loop { circle: bool },
    /// The apex's node and its four rays.
    Node,
    /// Two cut generators, no node.
    Lines,
    /// The tangent generator, no carrier.
    Tangent,
    /// The apex alone, no carrier.
    Apex,
    /// The open conic's branches, no carrier.
    Open(OpenConic, usize),
}

/// A pose, in the base frame: a label, the plane's origin and normal, the
/// region's centre and radius, and what is listed.
type Pose = (&'static str, [f64; 3], Vec3<f64>, ([f64; 3], f64), Listed);

/// The poses ([`Pose`]).
fn poses() -> Vec<Pose> {
    let (s, c) = ALPHA.sin_cos();
    let near = ([0.0, 0.0, 0.3], 3.0);
    vec![
        (
            "axis-normal circle",
            [0.0, 0.0, 1.0],
            Vec3::unit_z(),
            near,
            Listed::Loop { circle: true },
        ),
        (
            "tilted ellipse",
            [0.0, 0.0, 1.0],
            Vec3::new(0.0, 0.2_f64.sin(), 0.2_f64.cos()),
            near,
            Listed::Loop { circle: false },
        ),
        (
            "the plane holding the axis, the apex held",
            [0.0, 0.0, 0.0],
            Vec3::unit_x(),
            near,
            Listed::Node,
        ),
        (
            "an oblique plane through the apex, the apex held",
            [0.0, 0.0, 0.0],
            Vec3::new(0.3_f64.cos(), 0.0, 0.3_f64.sin()),
            near,
            Listed::Node,
        ),
        (
            "the plane holding the axis, the apex clear",
            [0.0, 0.0, 0.0],
            Vec3::unit_x(),
            ([0.0, 0.0, 2.5], 1.5),
            Listed::Lines,
        ),
        (
            "tangent along a generator",
            [0.0, 0.0, 0.0],
            Vec3::new(c, 0.0, s),
            near,
            Listed::Tangent,
        ),
        (
            "clearing the cone at its apex",
            [0.0, 0.0, 0.0],
            Vec3::unit_z(),
            near,
            Listed::Apex,
        ),
        (
            "parabola",
            [0.3, 0.0, 0.0],
            Vec3::new(c, 0.0, s),
            near,
            Listed::Open(OpenConic::Parabola, 1),
        ),
        (
            "hyperbola",
            [0.3, 0.0, 0.0],
            Vec3::unit_x(),
            near,
            Listed::Open(OpenConic::Hyperbola, 2),
        ),
    ]
}

/// The section of `a` against `b` over `region`, built.
fn built(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: ExtentBall<f64>,
    what: &str,
) -> PairSection<f64> {
    match geom_brep::pair_section(a, b, Some(region), None::<NoLane>, band()) {
        Ok(SectionRead::Built(section)) => section,
        other => panic!("{what}: the value builds, got {other:?}"),
    }
}

/// The span a component's carrier is listed over, with its curve.
fn span_of(c: &SectionComponent<f64>) -> (&Curve3<f64>, (f64, f64)) {
    match &c.carrier {
        ClassCarrier::Span { curve, span } => (curve, *span),
        other => panic!("a ray's carrier is a span, got {other:?}"),
    }
}

/// **Every plane × cone pose lists its components, in both member
/// orders, at both placements**. Each loop is the whole closed curve
/// (`ClassCarrier::Closed`, a circle or an ellipse) winding about the
/// cone alone, in the order asked; the line pair is the apex's node
/// with one ray per node ray, or two cut generators where the region
/// stands clear of the apex; the tangent generator and the apex touch
/// carry nothing, under the decided rows; each open-conic branch carries
/// nothing, its witness on both surfaces. A pose that reads elsewhere,
/// lists another count, shape, carrier or winding, names a ray twice, or
/// decides another row: red. Red against an arm that lists the rays with
/// no node (the apex then names no node), against one that lists the
/// open conic as nothing (its branches then vanish), and against one
/// that reverses the winding's order.
#[test]
fn every_plane_cone_pose_lists_its_components() {
    for at in [Placed::identity(), Placed::moved()] {
        let k = cone(at);
        let apex = at.point(Point3::origin());
        for (what, origin, normal, (centre, r), listed) in poses() {
            let p = plane(at, origin, normal);
            let region = ball(at, centre, r);
            for plane_first in [true, false] {
                let what = format!(
                    "{what}, moved {}, plane first {plane_first}",
                    at.angle != 0.0
                );
                let (a, b) = if plane_first { (&p, &k) } else { (&k, &p) };
                let section = built(a, b, region, &what);
                let PairPose::PlaneCone(pose) = section.pose() else {
                    panic!("{what}: the plane × cone pose, got {:?}", section.pose());
                };
                let (x, y) = pose.operands();
                assert!(
                    x.kind() == a.kind() && y.kind() == b.kind(),
                    "{what}: the operands in the order asked"
                );
                let components = section
                    .counted()
                    .expect("a closed form counts its components");
                let winds = if plane_first {
                    [false, true]
                } else {
                    [true, false]
                };
                for c in components {
                    if let Some(w) = c.witness {
                        assert!(
                            off_plane(&p, w) < 1e-9 && off_cone(at, w) < 1e-9,
                            "{what}: a witness on both surfaces, got {w:?}"
                        );
                    }
                }
                let apex_rows = matches!(
                    listed,
                    Listed::Node | Listed::Lines | Listed::Tangent | Listed::Apex
                );
                let coincident: Vec<_> = section.coincidences().map(|(c, _)| c).collect();
                assert_eq!(
                    coincident,
                    if apex_rows {
                        vec![geom_brep::Coincident::ConeApex]
                    } else {
                        vec![]
                    },
                    "{what}: the apex on the plane, decided"
                );
                assert_eq!(
                    section.tangency().map(|z| z.decision.name()),
                    (listed == Listed::Tangent).then_some("pn_apex_section"),
                    "{what}: the decided tangency"
                );
                match listed {
                    Listed::Loop { circle } => {
                        let [c] = components else {
                            panic!("{what}: one loop, got {components:?}");
                        };
                        assert_eq!(c.shape, ComponentShape::Loop, "{what}: a loop");
                        assert_eq!(c.winds, winds, "{what}: winding about the cone alone");
                        assert!(
                            match &c.carrier {
                                ClassCarrier::Closed(Curve3::Circle(_)) => circle,
                                ClassCarrier::Closed(Curve3::Ellipse(_)) => !circle,
                                _ => false,
                            },
                            "{what}: the whole conic, got {:?}",
                            c.carrier
                        );
                        assert!(section.nodes().is_empty(), "{what}: no node");
                    }
                    Listed::Node => {
                        node_rows(&what, &section, (&p, at, apex, region), plane_first);
                    }
                    Listed::Lines => {
                        assert!(section.nodes().is_empty(), "{what}: no node");
                        assert_eq!(components.len(), 2, "{what}: two generators");
                        for c in components {
                            let (curve, (lo, hi)) = span_of(c);
                            let ComponentShape::Open { ends } = c.shape else {
                                panic!("{what}: an open span");
                            };
                            assert!(
                                ends.cut && ends.nodes.nodes() == [None, None],
                                "{what}: cut, no node"
                            );
                            for t in [lo, hi] {
                                let q = curve.eval(t);
                                assert!(
                                    (region.stand_off(q)).abs() < 1e-9,
                                    "{what}: the span ends on the region's boundary, got {q:?}"
                                );
                            }
                        }
                    }
                    Listed::Tangent => {
                        let [c] = components else {
                            panic!("{what}: one generator, got {components:?}");
                        };
                        assert!(
                            matches!(c.carrier, ClassCarrier::Unminted(NoCarrier::Tangent)),
                            "{what}: the tangent generator carries nothing, got {:?}",
                            c.carrier
                        );
                    }
                    Listed::Apex => {
                        let [c] = components else {
                            panic!("{what}: the apex, got {components:?}");
                        };
                        assert_eq!(c.shape, ComponentShape::Point, "{what}: a point");
                        assert!(
                            matches!(c.carrier, ClassCarrier::Unminted(NoCarrier::ApexTouch))
                                && c.witness.is_some_and(|w| (w - apex).norm() < 1e-12),
                            "{what}: the apex touch, got {c:?}"
                        );
                    }
                    Listed::Open(conic, n) => {
                        let why = match conic {
                            OpenConic::Parabola => NoCarrier::Parabola,
                            OpenConic::Hyperbola => NoCarrier::Hyperbola,
                        };
                        assert!(
                            components.len() == n
                                && components.iter().all(|c| matches!(c.carrier, ClassCarrier::Unminted(w) if w == why)
                                    && c.witness.is_some()
                                    && matches!(c.shape, ComponentShape::Open { ends } if ends.cut)),
                            "{what}: {n} branches with no carrier, got {components:?}"
                        );
                        assert_eq!(why.open_conic(), Some(conic), "{what}: the conic named");
                    }
                }
            }
        }
    }
}

/// The node's rows: one node at the apex, its normal the plane's, its
/// lines the two generators, the cone `above` exactly where sector 0's
/// bisector runs inside the cone's solid (either nappe), read off the
/// cone's own half-angle; four rays, each a span of its generator from
/// the apex out to the region's boundary, ending at the node by the ray
/// it leaves along, each ray named once.
fn node_rows(
    what: &str,
    section: &PairSection<f64>,
    (p, at, apex, region): (&Surface<f64>, Placed, Point3<f64>, ExtentBall<f64>),
    plane_first: bool,
) {
    let [node] = section.nodes() else {
        panic!("{what}: the apex's node, got {:?}", section.nodes());
    };
    let Surface::Plane { frame } = p else {
        panic!("a plane")
    };
    assert!((node.point - apex).norm() < 1e-12, "{what}: at the apex");
    assert!(
        node.normal
            .normalize()
            .cross(frame.axis().normalize())
            .norm()
            < 1e-12,
        "{what}: the plane's normal"
    );
    let bisector = node.lines[0].normalize() + node.lines[1].normalize();
    let axis = at.vec(Vec3::unit_z());
    let inside = (axis.dot(bisector).abs() / bisector.norm()).acos() < ALPHA;
    let cone_side = if plane_first {
        PairSide::Second
    } else {
        PairSide::First
    };
    assert_eq!(
        node.above,
        if inside { cone_side } else { cone_side.other() },
        "{what}: the surface above sector 0 (its bisector inside the cone: {inside})"
    );
    let components = section.counted().unwrap();
    assert_eq!(components.len(), 4, "{what}: four rays");
    let mut named = [false; 4];
    for (k, c) in components.iter().enumerate() {
        let (curve, (lo, hi)) = span_of(c);
        let ComponentShape::Open { ends } = c.shape else {
            panic!("{what}: ray {k} is open");
        };
        let (at_node, far, end) = match (ends.nodes.start, ends.nodes.end) {
            (Some(end), None) => (lo, hi, end),
            (None, Some(end)) => (hi, lo, end),
            other => panic!("{what}: ray {k} ends at the node once, got {other:?}"),
        };
        assert_eq!(end.node, 0, "{what}: ray {k}'s node");
        assert!(ends.cut, "{what}: ray {k} is cut at the region");
        let ray = SectionNode::<f64>::ray_index(end.line, end.sense);
        assert!(!named[ray], "{what}: ray {ray} named twice");
        named[ray] = true;
        let (q0, q1) = (curve.eval(at_node), curve.eval(far));
        assert!(
            (q0 - apex).norm() < 1e-12,
            "{what}: ray {k} leaves the apex"
        );
        assert!(
            region.stand_off(q1).abs() < 1e-9,
            "{what}: ray {k} runs to the region's boundary"
        );
        assert!(
            off_cone(at, q1) < 1e-9 && off_plane(p, q1) < 1e-9,
            "{what}: ray {k} lies on both surfaces"
        );
        let heading = (q1 - q0).normalize();
        let listed = node.rays()[ray].normalize();
        assert!(
            heading.cross(listed).norm() < 1e-9 && heading.dot(listed) > 0.0,
            "{what}: ray {k} leaves along the node's ray {ray}: {heading:?} against {listed:?}"
        );
    }
}

/// **Each pose carries as its components say, and a site reads where it
/// lies**: the loops and the line pair carry exactly; the tangent
/// generator, the apex touch and each open conic refuse the carry naming
/// what carries nothing, the open conic by its conic. On the apex's node
/// the apex reads `AtNode`, and a point a third of the way along each ray
/// reads its foot on that ray. Red against a carry that drops the open
/// conic's branches (it then carries empty), and against rays that name
/// one another's components.
#[test]
fn each_pose_carries_as_its_components_say() {
    for at in [Placed::identity(), Placed::moved()] {
        let k = cone(at);
        let apex = at.point(Point3::origin());
        for (what, origin, normal, (centre, r), listed) in poses() {
            let p = plane(at, origin, normal);
            let region = ball(at, centre, r);
            for plane_first in [true, false] {
                let what = format!(
                    "{what}, moved {}, plane first {plane_first}",
                    at.angle != 0.0
                );
                let (a, b) = if plane_first { (&p, &k) } else { (&k, &p) };
                let section = built(a, b, region, &what);
                let carried = section.carry(None::<NoLane>, band());
                let refused = |want: NoCarrier| match &carried {
                    Err(CarryError::Refused(CarryRefusal::Unminted(why))) => *why == want,
                    _ => false,
                };
                match listed {
                    Listed::Loop { .. } | Listed::Lines => {
                        let carried =
                            carried.unwrap_or_else(|e| panic!("{what}: carried, got {e:?}"));
                        assert_eq!(
                            carried.components().len(),
                            section.counted().unwrap().len(),
                            "{what}: every component carried"
                        );
                    }
                    Listed::Node => {
                        let carried =
                            carried.unwrap_or_else(|e| panic!("{what}: carried, got {e:?}"));
                        assert!(
                            matches!(carried.site(apex, band()), Ok(SiteReading::AtNode(0))),
                            "{what}: the apex is the node"
                        );
                        for (j, c) in carried.components().iter().enumerate() {
                            let (lo, hi) = c.span;
                            let q = c.carrier.eval(lo + (hi - lo) / 3.0);
                            let got = carried.site(q, band());
                            assert!(
                                matches!(got, Ok(SiteReading::OnArc(foot)) if foot.component == j),
                                "{what}: a site on ray {j} reads its foot there, got {got:?}"
                            );
                        }
                    }
                    Listed::Tangent => {
                        assert!(refused(NoCarrier::Tangent), "{what}: got {carried:?}")
                    }
                    Listed::Apex => {
                        assert!(refused(NoCarrier::ApexTouch), "{what}: got {carried:?}")
                    }
                    Listed::Open(conic, _) => {
                        let Err(CarryError::Refused(CarryRefusal::Unminted(why))) = &carried else {
                            panic!("{what}: the open conic refuses the carry, got {carried:?}");
                        };
                        assert_eq!(why.open_conic(), Some(conic), "{what}: naming the conic");
                    }
                }
            }
        }
    }
}

/// **A plane within the band of a generator's direction escalates, never
/// snapped to an ellipse.** The parabola's plane turned by `θ` toward
/// the ellipses has the conic-type margin `D = −sin θ`, levered at the
/// region's reach from the apex. Turned so the levered margin sits
/// between the band's thresholds, the pose escalates `pn_conic_type`;
/// turned four band-widths clear, it is the ellipse, whole. Both orders,
/// both placements.
#[test]
fn a_near_parabola_escalates_and_is_never_snapped_to_an_ellipse() {
    let b = band();
    for at in [Placed::identity(), Placed::moved()] {
        let k = cone(at);
        let region = ball(at, [0.0, 0.0, 0.3], 3.0);
        let lever = 0.3 + 3.0;
        let turned = |margin: f64| {
            let theta = (margin / lever).asin();
            plane(
                at,
                [0.3, 0.0, 0.0],
                Vec3::new((ALPHA + theta).cos(), 0.0, (ALPHA + theta).sin()),
            )
        };
        let sliver = (b.zero() * b.escalate()).sqrt();
        for plane_first in [true, false] {
            let read = |p: &Surface<f64>| {
                let (x, y) = if plane_first { (p, &k) } else { (&k, p) };
                geom_brep::pair_section(x, y, Some(region), None::<NoLane>, b)
            };
            let got = read(&turned(sliver));
            assert!(
                matches!(&got, Err(geom_brep::SectionError::Escalated(d)) if d.predicate == Some("pn_conic_type")),
                "in band, plane first {plane_first}: the conic type escalates, got {got:?}"
            );
            let got = read(&turned(4.0 * b.escalate()));
            let Ok(SectionRead::Built(section)) = &got else {
                panic!("past the band, plane first {plane_first}: built, got {got:?}");
            };
            assert!(
                matches!(
                    section.counted(),
                    Some([c]) if matches!(c.carrier, ClassCarrier::Closed(Curve3::Ellipse(_)))
                ),
                "past the band, plane first {plane_first}: the ellipse, got {:?}",
                section.counted()
            );
        }
    }
}

/// REVIEW PROBE (PR 9603): one site reading, in a word.
fn review_9603_reading(got: Result<SiteReading<f64>, geom_brep::SiteRefusal>) -> String {
    match got {
        Ok(SiteReading::AtNode(n)) => format!("AtNode({n})"),
        Ok(SiteReading::OnArc(foot)) => format!("OnArc({})", foot.component),
        Err(e) => {
            let s = format!("{e:?}");
            format!("Err {}", s.chars().take(150).collect::<String>())
        }
    }
}

/// REVIEW PROBE (PR 9603): sites along every line component of a carried
/// section, near each end of its span, as multiples of ε from the end
/// (negative: past it). Prints one line per site and always fails, so
/// the table reaches the log.
#[test]
fn review_9603_sites_near_the_ends_of_line_components() {
    let eps = geom_core::Tol::witness().eps();
    let offs = [
        -1e6, -1e3, -10.0, -3.0, -1.0, -0.5, -1e-3, 0.0, 1e-3, 0.5, 1.0, 2.0, 3.0, 5.0, 10.0,
        100.0, 1e3, 1e6,
    ];
    let at = Placed::identity();
    let k = cone(at);
    let through_axis = plane(at, [0.0, 0.0, 0.0], Vec3::unit_x());
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, -3.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let chord_plane = plane(at, [0.5, 0.0, 0.0], Vec3::unit_x());
    let cases: Vec<(&str, PairSection<f64>)> = vec![
        (
            "plane x cone node",
            built(&through_axis, &k, ball(at, [0.0, 0.0, 0.3], 3.0), "node"),
        ),
        (
            "plane x cone cut lines",
            built(&through_axis, &k, ball(at, [0.0, 0.0, 2.5], 1.5), "lines"),
        ),
        (
            "plane x cylinder rulings",
            built(
                &chord_plane,
                &cylinder,
                ball(at, [0.0, 0.0, 0.0], 2.0),
                "rulings",
            ),
        ),
    ];
    let mut lines = Vec::new();
    for (what, section) in &cases {
        let carried = match section.carry(None::<NoLane>, band()) {
            Ok(c) => c,
            Err(e) => {
                lines.push(format!("R9603S|{what}|carry refused {e:?}"));
                continue;
            }
        };
        for (j, c) in carried.components().iter().enumerate() {
            let (lo, hi) = c.span;
            for (end, t0, inward) in [("lo", lo, 1.0), ("hi", hi, -1.0)] {
                for off in offs {
                    let q = c.carrier.eval(t0 + inward * off * eps);
                    lines.push(format!(
                        "R9603S|eps={eps:e}|{what}|component {j} span=({lo:.6},{hi:.6})|end {end}|inside by {off:e} eps|{}",
                        review_9603_reading(carried.site(q, band()))
                    ));
                }
            }
        }
    }
    for l in &lines {
        eprintln!("{l}");
    }
    panic!("R9603S probe table printed: {} lines", lines.len());
}

/// REVIEW PROBE (PR 9603): the apex node's `above` on a line pair near
/// the tangent pose, over regions of several sizes, against the rows'
/// own oracle (sector 0's bisector inside the cone's solid). Prints one
/// line per pose and always fails, so the table reaches the log.
#[test]
fn review_9603_above_near_the_tangent_pose() {
    let b = band();
    let mut lines = Vec::new();
    for at in [Placed::identity(), Placed::moved()] {
        let k = cone(at);
        let axis = at.vec(Vec3::unit_z());
        for r in [3.0, 100.0, 1.0e4] {
            let region = ball(at, [0.0, 0.0, 0.3], r);
            let lever = 0.3 + r;
            for m in [4.0, 40.0, 400.0, 4.0e4] {
                let theta = (m * b.escalate() / lever).asin();
                let p = plane(
                    at,
                    [0.0, 0.0, 0.0],
                    Vec3::new((ALPHA - theta).cos(), 0.0, (ALPHA - theta).sin()),
                );
                for plane_first in [true, false] {
                    let (x, y) = if plane_first { (&p, &k) } else { (&k, &p) };
                    let head = format!(
                        "R9603A|moved={}|r={r:e}|levered D={m} escalates|D={:e}|plane_first={plane_first}",
                        at.angle != 0.0,
                        theta.sin()
                    );
                    match geom_brep::pair_section(x, y, Some(region), None::<NoLane>, b) {
                        Ok(SectionRead::Built(section)) => match section.nodes() {
                            [node] => {
                                let bisector =
                                    node.lines[0].normalize() + node.lines[1].normalize();
                                let off =
                                    (axis.dot(bisector).abs() / bisector.norm()).acos() - ALPHA;
                                let cone_side = if plane_first {
                                    PairSide::Second
                                } else {
                                    PairSide::First
                                };
                                let want = if off < 0.0 {
                                    cone_side
                                } else {
                                    cone_side.other()
                                };
                                lines.push(format!(
                                    "{head}|node|bisector off the cone by {off:e} rad|above={:?}|oracle={want:?}|{}|components={}",
                                    node.above,
                                    if node.above == want { "AGREES" } else { "DISAGREES" },
                                    section.counted().map_or(0, <[_]>::len)
                                ));
                            }
                            other => lines.push(format!(
                                "{head}|{} nodes|components={:?}",
                                other.len(),
                                section.counted().map(|c| c
                                    .iter()
                                    .map(|c| format!("{:?}", c.shape))
                                    .collect::<Vec<_>>())
                            )),
                        },
                        other => {
                            let s = format!("{other:?}");
                            lines.push(format!(
                                "{head}|{}",
                                s.chars().take(200).collect::<String>()
                            ));
                        }
                    }
                }
            }
        }
    }
    for l in &lines {
        eprintln!("{l}");
    }
    panic!("R9603A probe table printed: {} lines", lines.len());
}
