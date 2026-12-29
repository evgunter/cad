//! **A plane × cone pair is built on the section value in every pose**
//! (`geom_brep::pair_section`'s plane × cone arm, read over the
//! operation's region): the axis-normal circle and the tilted ellipse
//! are one whole loop each, winding about the cone; a plane through the
//! apex cutting the cone is the apex's node with four rays leaving it
//! where the region holds the apex, and two cut generators where it does
//! not; a plane through the apex tangent to the cone lists its generator
//! with no carrier under `geom_brep::SectionPoseRead::PlaneConeApexSection`'s tangency, and one clearing
//! the cone the apex alone; a parabola or a hyperbola lists each branch
//! the region holds a part of as its arc over the region. Every pose is
//! read with the cone about `z` through the origin and again moved to an
//! oblique axis and a moved apex, in both member orders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{
    CarryError, CarryRefusal, ClassCarrier, ComponentShape, ExtentBall, NoCarrier, OpenConic,
    PairPose, PairSection, SectionComponent, SectionNode, SectionRead, SiteReading, SiteRefusal,
};
use geom_core::test_support::Placed;
use geom_core::{NoLane, Point3, Vec3};

/// The cone's half-angle.
const ALPHA: f64 = 0.5;

/// The cone of half-angle [`ALPHA`] about `z` with its apex at the
/// origin, placed.
fn cone(at: Placed) -> Surface<f64> {
    let axis = at.vec(Vec3::unit_z());
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(at.point(Point3::origin()), axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(ALPHA),
    ))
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
    /// The open conic's branches the region holds a part of, each its arc.
    Open(OpenConic, usize),
    /// Nothing: the region holds none of the loop, or not the apex the
    /// plane touches the cone at (`apex`, its row decided).
    Clear { apex: bool },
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
            "an axis-normal circle clear of the region",
            [0.0, 0.0, 1.0],
            Vec3::unit_z(),
            ([0.0, 0.0, -3.0], 1.0),
            Listed::Clear { apex: false },
        ),
        (
            "clearing the cone at its apex, the apex clear of the region",
            [0.0, 0.0, 0.0],
            Vec3::unit_z(),
            ([0.0, 0.0, 2.5], 1.5),
            Listed::Clear { apex: true },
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
        (
            "hyperbola, one branch in the region",
            [0.3, 0.0, 0.0],
            Vec3::unit_x(),
            ([0.0, 0.0, 2.0], 1.5),
            Listed::Open(OpenConic::Hyperbola, 1),
        ),
        (
            "hyperbola, its vertex clear of the region",
            [0.3, 0.0, 0.0],
            Vec3::unit_x(),
            ([0.3, 1.0, 2.0], 0.5),
            Listed::Open(OpenConic::Hyperbola, 1),
        ),
        (
            "hyperbola, the region between its branches",
            [0.3, 0.0, 0.0],
            Vec3::unit_x(),
            ([0.3, 0.0, 0.0], 0.5),
            Listed::Open(OpenConic::Hyperbola, 0),
        ),
        (
            "parabola clear of the region",
            [0.3, 0.0, 0.0],
            Vec3::new(c, 0.0, s),
            ([0.0, 0.0, -2.0], 1.0),
            Listed::Open(OpenConic::Parabola, 0),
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
/// carry nothing, under the decided rows. A pose that reads elsewhere,
/// lists another count, shape, carrier or winding, names a ray twice, or
/// decides another row: red. An open conic lists each branch the region
/// holds a part of ([`open_rows`]). A loop the region holds none of, and an
/// apex touch the region does not hold, list nothing. The section is
/// levered from the apex across the region, which the poses hold off
/// their region's centre. Red against an arm that lists the rays with
/// no node (the apex then names no node), against one that lists both of
/// a hyperbola's branches whatever the region, against one that
/// reverses the winding's order, against one that lists the loop and the
/// apex point whatever the region, and against one that levers the
/// section from the region's centre.
#[test]
fn every_plane_cone_pose_lists_its_components() {
    for at in [Placed::identity(), Placed::oblique()] {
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
                assert_eq!(
                    section.lever().length(),
                    region.lever_from(apex).length(),
                    "{what}: the section levered from the apex across the region"
                );
                let apex_rows = matches!(
                    listed,
                    Listed::Node
                        | Listed::Lines
                        | Listed::Tangent
                        | Listed::Apex
                        | Listed::Clear { apex: true }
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
                    (listed == Listed::Tangent)
                        .then_some(geom_brep::SectionPoseRead::PlaneConeApexSection.erased()),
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
                        node_rows(&what, &section, (&p, at, apex, region));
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
                        assert_eq!(components.len(), n, "{what}: {n} branches");
                        open_rows(&what, components, conic, (&p, at, region));
                    }
                    Listed::Clear { .. } => {
                        assert!(
                            components.is_empty() && section.nodes().is_empty(),
                            "{what}: nothing the region holds, got {components:?}"
                        );
                    }
                }
            }
        }
    }
}

/// An open conic's rows: each component an arc cut at both ends, no
/// node, its carrier on both surfaces over its whole span and its ends
/// outside the region; and every point of the section in the region on
/// one of them. Those points are read off the cone's rulings, with no
/// conic formula: the ruling at azimuth `u` from the apex, on either
/// nappe, meets the plane at one point. Red against an arc cut short of
/// the region (a point in it then lies on no arc).
fn open_rows(
    what: &str,
    components: &[SectionComponent<f64>],
    conic: OpenConic,
    (p, at, region): (&Surface<f64>, Placed, ExtentBall<f64>),
) {
    let arcs: Vec<_> = components
        .iter()
        .map(|c| {
            assert!(
                matches!(c.shape, ComponentShape::Open { ends }
                    if ends.cut && ends.nodes.nodes() == [None, None]),
                "{what}: an arc cut at both ends, got {:?}",
                c.shape
            );
            let (curve, (lo, hi)) = span_of(c);
            assert!(matches!(curve, Curve3::Nurbs(_)), "{what}: {curve:?}");
            for k in 0..=16 {
                let q = curve.eval(lo + (hi - lo) * f64::from(k) / 16.0);
                assert!(
                    off_plane(p, q) < 1e-12 && off_cone(at, q) < 1e-12,
                    "{what}: the arc on both surfaces, got {q:?}"
                );
            }
            for t in [lo, hi] {
                assert!(
                    region.stand_off(curve.eval(t)) > 0.0,
                    "{what}: the arc runs out of the region, conic {conic:?}"
                );
            }
            // Seeds for a foot, by the nearest.
            let seeds: Vec<_> = (0..=64)
                .map(|k| lo + (hi - lo) * f64::from(k) / 64.0)
                .map(|t| (t, curve.eval(t)))
                .collect();
            (curve, seeds)
        })
        .collect();
    let Surface::Plane { frame } = p else {
        panic!("a plane")
    };
    let apex = at.point(Point3::origin());
    let (s, c) = ALPHA.sin_cos();
    let mut held = vec![0; arcs.len()];
    for k in 0..24 {
        let (sin, cos) = (f64::from(k) * core::f64::consts::PI / 12.0).sin_cos();
        let ruling = at.vec(Vec3::new(s * cos, s * sin, c));
        let q =
            apex + ruling * ((frame.origin() - apex).dot(frame.axis()) / ruling.dot(frame.axis()));
        if region.stand_off(q) >= 0.0 {
            continue;
        }
        let on: Vec<usize> = arcs
            .iter()
            .enumerate()
            .filter(|(_, (curve, seeds))| {
                let near = seeds
                    .iter()
                    .min_by(|a, b| (a.1 - q).norm().total_cmp(&(b.1 - q).norm()))
                    .unwrap()
                    .0;
                let t = curve.foot(q, near, band()).seed();
                (curve.eval(t) - q).norm() < 1e-9
            })
            .map(|(i, _)| i)
            .collect();
        let [i] = on[..] else {
            panic!("{what}: a section point in the region on one arc, {q:?} on {on:?}")
        };
        held[i] += 1;
    }
    assert!(
        held.iter().all(|&n| n > 0),
        "{what}: each arc listed holds a section point in the region: {held:?}"
    );
}

/// The node's rows: one node at the apex, its normal the plane's (red
/// against a node whose normal is negated), its
/// lines the two generators, sector 0's bisector inside the cone's solid
/// (either nappe), read off the cone's own half-angle, and no surface
/// `above` there; four rays, each a span of its generator from
/// the apex out to the region's boundary, ending at the node by the ray
/// it leaves along, each ray named once.
fn node_rows(
    what: &str,
    section: &PairSection<f64>,
    (p, at, apex, region): (&Surface<f64>, Placed, Point3<f64>, ExtentBall<f64>),
) {
    let [node] = section.nodes() else {
        panic!("{what}: the apex's node, got {:?}", section.nodes());
    };
    let Surface::Plane { frame } = p else {
        panic!("a plane")
    };
    assert!((node.point - apex).norm() < 1e-12, "{what}: at the apex");
    let (normal, plane_normal) = (node.normal.normalize(), frame.axis().normalize());
    assert!(
        normal.cross(plane_normal).norm() < 1e-12 && normal.dot(plane_normal) > 0.0,
        "{what}: the plane's normal, in its sense: {normal:?} against {plane_normal:?}"
    );
    let bisector = node.lines[0].normalize() + node.lines[1].normalize();
    let axis = at.vec(Vec3::unit_z());
    let inside = (axis.dot(bisector).abs() / bisector.norm()).acos() < ALPHA;
    assert!(inside, "{what}: sector 0 is inside the cone");
    assert_eq!(node.above, None, "{what}: no surface is above at an apex");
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
/// lies**: the loops, the line pair and each open conic's branches carry
/// exactly; the tangent generator and the apex touch refuse the carry
/// naming what carries nothing. A point of an open conic's branch reads
/// its foot on that branch, and one a hundredth off the plane lies on no
/// component. On the apex's node
/// the apex reads `AtNode`, and a point a third of the way along each ray
/// reads its foot on that ray. A cut generator, a line component with no
/// node end, reads no span: a site a thousandth past either of its cut
/// ends reads its foot on it. Red against a carry that refuses the open
/// conic's branches or drops one, against rays that name
/// one another's components, and against a span read on every open line
/// component (the past site then reads off it).
#[test]
fn each_pose_carries_as_its_components_say() {
    for at in [Placed::identity(), Placed::oblique()] {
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
                    Listed::Loop { .. } | Listed::Lines | Listed::Clear { .. } => {
                        let carried =
                            carried.unwrap_or_else(|e| panic!("{what}: carried, got {e:?}"));
                        assert_eq!(
                            carried.components().len(),
                            section.counted().unwrap().len(),
                            "{what}: every component carried"
                        );
                        if let Listed::Lines = listed {
                            // A cut generator has no node end, so it reads
                            // no span: a site on it a thousandth past
                            // either cut end reads its foot there.
                            for (j, c) in carried.components().iter().enumerate() {
                                let (lo, hi) = c.span();
                                for t in [lo - 1e-3, hi + 1e-3] {
                                    let got = carried.site(c.carrier().eval(t), band());
                                    assert!(
                                        matches!(got, Ok(SiteReading::OnArc(foot)) if foot.component == j),
                                        "{what}: a site past a cut end of generator {j} reads \
                                         its foot there, got {got:?}"
                                    );
                                }
                            }
                        }
                    }
                    Listed::Node => {
                        let carried =
                            carried.unwrap_or_else(|e| panic!("{what}: carried, got {e:?}"));
                        assert!(
                            matches!(carried.site(apex, band()), Ok(SiteReading::AtNode(0))),
                            "{what}: the apex is the node"
                        );
                        for (j, c) in carried.components().iter().enumerate() {
                            let (lo, hi) = c.span();
                            let q = c.carrier().eval(lo + (hi - lo) / 3.0);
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
                    Listed::Open(_, n) => {
                        let carried =
                            carried.unwrap_or_else(|e| panic!("{what}: carried, got {e:?}"));
                        assert_eq!(carried.components().len(), n, "{what}: each branch");
                        let normal = at.vec(normal.normalize());
                        for (j, c) in carried.components().iter().enumerate() {
                            let (lo, hi) = c.span();
                            for k in 1..4 {
                                let q = c.carrier().eval(lo + (hi - lo) * f64::from(k) / 4.0);
                                let got = carried.site(q, band());
                                assert!(
                                    matches!(got, Ok(SiteReading::OnArc(foot)) if foot.component == j),
                                    "{what}: a site on branch {j} reads its foot there, got {got:?}"
                                );
                                let got = carried.site(q + normal * 0.01, band());
                                assert!(
                                    matches!(got, Err(SiteRefusal::Desync(_))),
                                    "{what}: a site off branch {j} is on no component, got {got:?}"
                                );
                            }
                        }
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
/// between the band's thresholds, the pose escalates `geom_brep::SectionPoseRead::PlaneConeType`;
/// turned four band-widths clear, it is the ellipse, whole. Both orders,
/// both placements.
#[test]
fn a_near_parabola_escalates_and_is_never_snapped_to_an_ellipse() {
    let b = band();
    for at in [Placed::identity(), Placed::oblique()] {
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
                matches!(&got, Err(geom_brep::SectionError::Escalated(d)) if d.predicate == geom_brep::SectionPoseRead::PlaneConeType.erased()),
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

/// **An arc that does not mint refuses with its own cause.** Over a region
/// so large that the closed form's ends round off the hyperbola by more
/// than the band, each branch is listed with the arc's refusal, and the
/// carry gives that refusal and the conic. Red where the carry answers that
/// the kernel mints no such carrier.
#[test]
fn an_arc_that_does_not_mint_refuses_the_carry_with_its_cause() {
    let at = Placed::oblique();
    let r = 1e20 * band().zero();
    let section = built(
        &plane(at, [0.3, 0.0, 0.0], Vec3::unit_x()),
        &cone(at),
        ball(at, [0.0, 0.0, 0.0], r),
        "a huge region",
    );
    let causes: Vec<_> = section
        .counted()
        .unwrap()
        .iter()
        .map(|c| match &c.carrier {
            ClassCarrier::ArcRefused { conic, source } => (*conic, source.clone()),
            other => panic!("no arc mints over {r:e}, got {other:?}"),
        })
        .collect();
    let first = causes.first().expect("the region holds both branches");
    match section.carry(None::<NoLane>, band()) {
        Err(CarryError::Refused(CarryRefusal::OpenArc { conic, source })) => {
            assert_eq!((conic, source), *first, "the first branch's own cause");
        }
        other => panic!("the arc's refusal, got {other:?}"),
    }
}
