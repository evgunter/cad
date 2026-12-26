//! **A corner is read by where its edges go, and not by a spline's fitted
//! slope**: the Boolean's and the splitter's corners at a vertex that a
//! spline edge leaves at a slope its two faces do not have.
//!
//! The body is a prism over a triangle with a corner of 0.7 rad at the
//! origin, all its faces planes. An edge out of the origin is a straight
//! spline that starts off along another way, in or out of its faces, and is
//! back on its line within `4/9·h`, `h` a tenth of ε: certified as the meeting
//! of its two faces, as every such edge is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::star::{Departure, ground};
use crate::test_support_fixtures::{brick, describe_as_intersections, prism_z, split_plane};
use crate::{AtRestBody, Body, BooleanError, BooleanResult, EdgeKey};
use geom::{Curve3, NurbsCurve3};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point3, Tol, Vec3};

type V = Vec3<f64>;

fn tol() -> Tol {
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

/// The prism, one metre high, each edge that `hooks` names a spline that
/// leaves the origin along its `way`.
fn prism(hooks: &[(V, V)]) -> AtRestBody<f64> {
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
        let carrier = Curve3::Nurbs(std::sync::Arc::new(curve));
        let (f, g) = crate::readback::edge_sides(&body, e).unwrap().faces();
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
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    crate::finish::finish(crate::Built::of(body), tol()).unwrap()
}

/// Base edges whose splines start off past their neighbour at the corner, or
/// out of the base: one of them, the other, and both.
fn hooked() -> [Vec<(V, V)>; 3] {
    let (x, y) = (at(0.0), at(CORNER));
    let (past, before) = (at(CORNER + 0.3), at(-0.3));
    [
        vec![(x, past)],
        vec![(y, before)],
        vec![(x, past), (y, before)],
    ]
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let to = crate::test_support::pinned_resolution(tol());
    let read = crate::mass_properties(body, tol(), to);
    read.unwrap().enclosure.volume
}

/// The brick six wide and three deep, its top's middle the origin and its
/// top's outward normal along `m`.
fn under(m: V) -> AtRestBody<f64> {
    let body: Body<f64> = brick((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0), tol());
    let m = m.normalize();
    let axis = V::unit_z().cross(m).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, m.z.acos());
    let turn = geom_core::test_support::rigid(&turn, tol());
    let body = crate::transform_rigid(&body, &turn).unwrap();
    crate::finish::finish(crate::Built::of(body), tol()).unwrap()
}

/// **A prism cut through its hooked corner has the volumes of the straight
/// one**, by a plane and by a brick's face: one that touches the corner alone,
/// and one that rises through the prism from it. Neither runs between an edge
/// and its spline's slope, where the spline itself crosses the plane inside
/// the band and the crossing refuses before any corner is read.
///
/// Red where a corner takes the splines' slopes: the base's corner reads
/// turned inside out, and the split and all three Booleans refuse, some of
/// them as broken invariants of the kernel's own.
#[test]
fn a_corner_of_hooked_splines_is_cut_as_the_straight_one() {
    let end = at(CORNER);
    let whole = end.y / 2.0;
    // Under `z = x/2 + 3y/10`, which stays inside the prism: the base's area
    // by the height over its centroid.
    let below = whole * (0.5 + 0.5 * end.x + 0.3 * end.y) / 3.0;
    let mut wrong = Vec::new();
    for hooks in hooked() {
        let body = prism(&hooks);
        for (m, outside) in [
            (V::new(1.0, 1.0, 1.0), 0.0),
            (V::new(-0.5, -0.3, 1.0), below),
        ] {
            let plane = split_plane(Point3::origin(), m, tol());
            let part = |part: &crate::SplitPart<f64>| part.body().map_or(0.0, volume);
            let got = crate::split(&body, &plane, tol()).map(|s| [part(&s.below), part(&s.above)]);
            let is = |got: f64, want: f64| (got - want).abs() < 1e-7;
            if !got
                .as_ref()
                .is_ok_and(|&[b, a]| is(b, outside) && is(a, whole - outside))
            {
                wrong.push(format!("{hooks:?}, {m:?}, split: {got:?}"));
            }
            let brick = under(m);
            let of = |got: Result<BooleanResult<f64>, BooleanError>| {
                got.map(|got| got.body().map_or(0.0, |b| volume(&b.body)))
            };
            for (op, got, want) in [
                ("∩", of(crate::intersect(&body, &brick, tol())), outside),
                (
                    "∖",
                    of(crate::subtract(&body, &brick, tol())),
                    whole - outside,
                ),
                (
                    "∪",
                    of(crate::union(&body, &brick, tol())),
                    108.0 + whole - outside,
                ),
            ] {
                if !got.as_ref().is_ok_and(|&v| is(v, want)) {
                    wrong.push(format!("{hooks:?}, {m:?}, {op}: {got:?}, not {want}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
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
            assert!(!left.is_fitted());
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
