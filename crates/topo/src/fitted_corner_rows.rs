//! **A corner is read by where its edges go, and not by a spline's fitted
//! slope**: the Boolean's and the splitter's corners at a vertex that a
//! spline edge leaves at a slope its two faces do not have.
//!
//! The body is a prism over a triangle with a corner of 0.7 rad at the
//! origin, all its faces planes. An edge out of the origin is a straight
//! spline that starts off along another way, in or out of its faces, and is
//! back on its line within `4/9·h`, `h` a tenth of ε: certified as the meeting
//! of its two faces, as every such edge is. What a cut makes of it is asked by
//! each engine's own rows of this name.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::star::{Departure, StarFault, ground};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops, prism_z};
use crate::{AtRestBody, Body, EdgeKey};
use geom::{Curve3, NurbsCurve3};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

pub(crate) type V = Vec3<f64>;

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// The unit in the base's plane at the angle `turn` from `x`.
fn at(turn: f64) -> V {
    V::new(turn.cos(), turn.sin(), 0.0)
}

/// The base's corner at the origin: between `x` and this angle.
const CORNER: f64 = 0.7;

/// How far along its edge a hooked spline is back on its line.
const BACK: f64 = 1e-4;

/// The edge from the origin to `axis`, and whether it runs from there.
fn out_of_the_origin(body: &Body<f64>, axis: V) -> (EdgeKey, bool) {
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let (o, far) = (Point3::origin(), Point3::origin() + axis);
    let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-9;
    body.edges()
        .find_map(|(e, _)| {
            let (a, b) = body.edge_vertices(e)?;
            let (a, b) = (point(a), point(b));
            let forward = near(a, o) && near(b, far);
            (forward || near(b, o) && near(a, far)).then_some((e, forward))
        })
        .expect("the edge")
}

/// Puts `e` on `curve`, run from 0 to 1, as the meeting of its two faces.
fn put_on_a_spline(body: &mut Body<f64>, e: EdgeKey, curve: NurbsCurve3<f64>) {
    let carrier = Curve3::Nurbs(std::sync::Arc::new(curve));
    let (f, g) = crate::readback::edge_sides(body, e).unwrap().faces();
    let surface = |f| body.get_face(f).unwrap().surface;
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(surface(f), surface(g)),
            selector: CurveSelector::Witness(carrier.eval(0.5)),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(e, spec, tol())
        .expect("the spline lies within ε of its two faces");
}

/// The prism, one metre high, each edge that `hooks` names a spline that
/// leaves the origin along its `way`.
pub(crate) fn prism(hooks: &[(V, V)]) -> AtRestBody<f64> {
    let end = at(CORNER);
    let mut body: Body<f64> =
        prism_z(&[(0.0, 0.0), (1.0, 0.0), (end.x, end.y)], 0.0, 1.0, tol()).body;
    describe_as_intersections(&mut body, tol());
    let o = Point3::origin();
    for &(axis, way) in hooks {
        let (e, forward) = out_of_the_origin(&body, axis);
        let on = |share: f64| o + axis * (BACK + (1.0 - BACK) * share);
        let mut points = vec![
            o,
            o + way * (0.1 * tol().eps()),
            o + axis * (BACK * 2.0 / 3.0),
            on(1.0 / 3.0),
            on(2.0 / 3.0),
            o + axis,
        ];
        let mut joint = BACK;
        if !forward {
            points.reverse();
            joint = 1.0 - BACK;
        }
        let knots = vec![0.0, 0.0, 0.0, 0.0, joint, joint, 1.0, 1.0, 1.0, 1.0];
        let knots = KnotVector::clamped(knots, 3).unwrap();
        let curve = NurbsCurve3::new(knots, points, vec![1.0; 6]).unwrap();
        put_on_a_spline(&mut body, e, curve);
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    crate::finish::finish(crate::Built::of(body), tol()).unwrap()
}

/// A roof hipped at both ends, over a base two metres wide that stands a metre
/// past the ridge at each. The ridge is a straight spline `length` long that
/// ends at the origin, `x` its way there, and its two faces, which fall by 5 mm
/// over the metre, meet at 0.01 rad. So a stretch `L` of it is one at which they
/// part by `L/100`.
pub(crate) fn roof(length: f64) -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let section = [(-1.0, -0.005), (1.0, -0.005), (0.0, 0.0)];
    let place = |y: f64, z: f64, end: f64| {
        let past = if z < 0.0 { 1.0 } else { 0.0 };
        let x = if end > 0.0 { past } else { -length - past };
        Point3::new(x, y, z)
    };
    let kind = FaceGeometry::Certified;
    prism_ops(&mut body, &section, (0.0, 1.0), place, kind, tol());
    describe_as_intersections(&mut body, tol());
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let ends = body.edges().find_map(|(e, _)| {
        let (a, b) = body.edge_vertices(e)?;
        let (a, b) = (point(a), point(b));
        (a.z == 0.0 && b.z == 0.0).then_some((e, a, b))
    });
    let (e, a, b) = ends.expect("the ridge");
    let points = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|t| a + (b - a) * t);
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let curve = NurbsCurve3::new(knots, points.to_vec(), vec![1.0; 4]).unwrap();
    put_on_a_spline(&mut body, e, curve);
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    crate::finish::finish(crate::Built::of(body), tol()).unwrap()
}

/// The area of [`roof`]'s section under its ridge.
pub(crate) const ROOF_SECTION: f64 = 0.005;

/// The volume of [`roof`] past either end of its ridge: a pyramid a metre long.
pub(crate) const ROOF_END: f64 = ROOF_SECTION * 2.0 / 3.0;

/// Lengths of [`roof`]'s ridge: one over which its faces part by half the
/// band's zero, and one over which they part past the band.
pub(crate) fn short_and_long() -> [f64; 2] {
    [50.0, 1e4].map(|k| k * tol().eps())
}

/// Base edges whose splines start off past their neighbour at the corner, or
/// out of the base: one of them, the other, and both.
pub(crate) fn hooked() -> [Vec<(V, V)>; 3] {
    let (x, y) = (at(0.0), at(CORNER));
    let (past, before) = (at(CORNER + 0.3), at(-0.3));
    [
        vec![(x, past)],
        vec![(y, before)],
        vec![(x, past), (y, before)],
    ]
}

pub(crate) fn volume(body: &AtRestBody<f64>) -> f64 {
    let to = crate::test_support::pinned_resolution(tol());
    let read = crate::mass_properties(body, tol(), to);
    read.unwrap().enclosure.volume
}

/// The planes that the prism is cut by, through its hooked corner: each one's
/// normal, and the volume it leaves behind it. One touches the corner alone,
/// and one rises through the prism from it, under `z = x/2 + 3y/10`, which stays
/// inside: the base's area by the height over its centroid. Neither runs between
/// an edge and its spline's slope, where the spline itself crosses the plane
/// inside the band and the crossing refuses before any corner is read.
pub(crate) fn cuts() -> [(V, f64); 2] {
    let end = at(CORNER);
    let below = whole() * (0.5 + 0.5 * end.x + 0.3 * end.y) / 3.0;
    [
        (V::new(1.0, 1.0, 1.0), 0.0),
        (V::new(-0.5, -0.3, 1.0), below),
    ]
}

/// The prism's volume.
pub(crate) fn whole() -> f64 {
    at(CORNER).y / 2.0
}

/// **A hooked edge's departure is its line's**, at both its ends, and so is
/// its course inside it, where its spline has another slope: a departure, the
/// middle of the hook and the edge's own middle.
#[test]
fn a_hooked_edge_leaves_along_its_line() {
    let band = Band::linear(tol()).unwrap();
    for (axis, way) in hooked().concat() {
        let body = prism(&[(axis, way)]);
        let (e, forward) = out_of_the_origin(&body, axis);
        let curve = body.edge(e).unwrap().certified().unwrap();
        let along = if forward { axis } else { -axis };
        let record = body.get_edge(e).unwrap();
        for (he, runs) in [(record.he_plus, along), (record.he_minus, -along)] {
            let vertex = body.get_half_edge(he).unwrap().start;
            let left = Departure::of(&body, vertex, he, band).unwrap();
            assert!(!left.by_slope());
            assert!((left.dir().get() - runs).norm() < 1e-12, "{left:?}");
        }
        for share in [0.025 * tol().eps(), 0.5] {
            let t = if forward { share } else { 1.0 - share };
            let p = curve.carrier().eval(t);
            let slope = curve.carrier().deriv(t).normalize();
            assert!(share > 0.1 || (slope - along).norm() > 0.1, "{slope:?}");
            let runs = ground::course(&body, e, (p, t), || Some(1.0), band).unwrap();
            assert!((runs - along).norm() < 1e-12, "at {t}: {runs:?}");
        }
    }
}

/// **A cut's corner reads the slope of a spline that is too short for its faces
/// to tell, and tier 3′ reads nothing there**; a longer one's direction is its
/// faces' at both.
#[test]
fn only_a_cut_reads_a_short_edge_by_its_slope() {
    let band = Band::linear(tol()).unwrap();
    let [short, long] = short_and_long().map(|length| {
        let body = roof(length);
        let ridge = |v| body.get_point(body.get_vertex(v).unwrap().point).unwrap().z == 0.0;
        let (e, start) = body
            .edges()
            .find_map(|(e, _)| {
                let (a, b) = body.edge_vertices(e)?;
                (ridge(a) && ridge(b)).then_some((e, a))
            })
            .expect("the ridge");
        let he = body.get_edge(e).unwrap().he_plus;
        let by_slope = |left: Result<Departure<f64>, _>| left.map(|left| left.by_slope());
        [
            by_slope(Departure::of(&body, start, he, band)),
            by_slope(Departure::of_a_cut(&body, start, he, band)),
        ]
    });
    assert!(
        matches!(
            short,
            [
                Err(StarFault::Direction(_, ground::Unsaid::Short)),
                Ok(true)
            ]
        ),
        "{short:?}"
    );
    assert!(matches!(long, [Ok(false), Ok(false)]), "{long:?}");
}

/// **A direction with an error is handed to a reader that charges none only
/// where the error moves no reading past the band's zero**, and never where the
/// reader has no length.
#[test]
fn a_course_is_sure_over_the_length_it_is_read_at() {
    use crate::link::{DirError, Heading};
    let band = Band::linear(tol()).unwrap();
    let said = |turn: f64| Heading {
        dir: geom_core::UnitVec3::squared(V::unit_x()),
        error: Some(DirError::Across { turn, lean: turn }),
    };
    let sure = |turn: f64, arm: Option<f64>| ground::sure_over(said(turn), || arm, band);
    let zero = band.zero();
    assert!(sure(0.4 * zero, Some(2.0)).is_ok());
    for (turn, arm) in [(0.6 * zero, Some(2.0)), (0.4 * zero, None)] {
        let got = sure(turn, arm);
        assert!(matches!(got, Err(ground::Unsaid::Undecided)), "{got:?}");
    }
    let exact = Heading::exact(said(0.0).dir);
    assert!(ground::sure_over(exact, || None, band).is_ok());
}
