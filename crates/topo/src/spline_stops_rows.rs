//! **A spline face's stops carry how far its trim is read from them**
//! ([`crate::spline_stops`]), on a unit cube whose top is a spline net,
//! and on a face across a closed chart's seam.

use std::sync::Arc;

use geom::{NurbsCurve2, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Interval, Point2, Point3, Real, Tol, Vec3};

use super::Axis;
use crate::cell_region::{
    BoundaryStop, CellRegion, StopError, cell_region, lift_boundary, station_region, witness,
};
use crate::construction::FaceSurface;
use crate::contain::{FaceContainment, FaceReader};
use crate::entity::HalfEdgeKey;
use crate::euler::MevSite;
use crate::live::BoundaryMember;
use crate::spline_region::rows::{round, seeded};
use crate::{Body, FaceKey};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The plane `z = 1` over the unit square as a biquadratic net, `x = u`,
/// `y = v`.
fn flat() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = [0.0, 0.5, 1.0]
        .into_iter()
        .flat_map(|x| [0.0, 0.5, 1.0].map(|y| Point3::new(x, y, 1.0)))
        .collect();
    NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
}

/// The unit cube under [`flat`], or that body turned, and its top face.
fn cube(turn: bool) -> (Body<f64>, FaceKey) {
    let (body, face) = crate::test_support_fixtures::cube_topped_by(flat());
    if !turn {
        return (body, face);
    }
    let motion = geom_core::RigidMotion::rotation_about_normalized_axis(
        Point3::origin(),
        Vec3::new(2.0, 3.0, 6.0).normalize(),
        0.9,
    )
    .and_then(|m| m.translated(Vec3::new(1.0, -2.0, 0.5)))
    .unwrap();
    (crate::transform_rigid(&body, &motion).unwrap(), face)
}

/// The top's net with each control point `k` moved by `by(k)` along the
/// net's own `(S_u, S_v, normal)`, its edges and their rows as they were.
fn moved(
    (mut body, face): (Body<f64>, FaceKey),
    by: impl Fn(usize) -> [f64; 3],
) -> (Body<f64>, FaceKey) {
    let net = body.face(face).unwrap().surface().unwrap();
    let jet = net.jet(0.5, 0.5);
    let axes = [jet.du, jet.dv, jet.du.cross(jet.dv)];
    let net = net.spline_chart().unwrap();
    let control = net
        .control()
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let by = by(k);
            *p + axes[0] * by[0] + axes[1] * by[1] + axes[2] * by[2]
        })
        .collect();
    let net = NurbsSurface::new(
        net.knot_values_u().clone(),
        net.knot_values_v().clone(),
        control,
        net.weights().to_vec(),
    )
    .unwrap();
    // The swap drops the face's rows, which are what these rows read.
    let (rows, joints) = (body.pcurves.clone(), body.joints.clone());
    // Lifts the vouching: the chart is moved off its edges on purpose.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(net)),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    (body.pcurves, body.joints) = (rows, joints);
    (body, face)
}

/// The errors of a face's stops, arcs then vertices.
fn errors(body: &Body<f64>, face: FaceKey) -> [Vec<StopError>; 2] {
    let (mut arcs, mut vertices) = (Vec::new(), Vec::new());
    for stop in lift_boundary(body, face, band()) {
        match stop {
            BoundaryStop::Arc(_, e) => arcs.push(e),
            BoundaryStop::Vertex(_, e) => vertices.push(e),
            BoundaryStop::Unreadable => panic!("the face resolves"),
        }
    }
    [arcs, vertices]
}

/// The region of the cell `1e-13` across at `(½, y)` of the top's chart.
fn region_at(body: &Body<f64>, face: FaceKey, y: f64) -> CellRegion {
    cell_at(body, face, (0.5, y), 1e-13)
}

/// The region of the cell `across` wide about `(u, v)` of `face`'s chart.
fn cell_at(body: &Body<f64>, face: FaceKey, (u, v): (f64, f64), across: f64) -> CellRegion {
    let h = 0.5 * across;
    let v = ((v - h).max(0.0), v + h);
    cell_region(body, face, (u - h, u + h), v, band())
}

/// What the door resolves on a trim with no error to speak of.
fn fine() -> f64 {
    8.0 * crate::cell_region::CHART_ROUNDING
}

/// The clamped Bézier net through `points` over `[0, end]`.
fn net<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    points: &[(f64, f64)],
    end: T,
) -> Pcurve<T> {
    let p = points.len() - 1;
    let knots = [vec![0.0; p + 1], vec![end.hi(); p + 1]].concat();
    Pcurve::General(Arc::new(
        NurbsCurve2::new(
            Knots::from(KnotVector::clamped(knots, p).unwrap()).fixture_at(T::from_f64),
            points
                .iter()
                .map(|&(u, v)| Point2::new(u, v).map(T::from_f64))
                .collect(),
            vec![T::one(); p + 1],
        )
        .unwrap(),
    ))
}

/// The row or column `by` beside the chart line from `a` to `b`, by arc
/// length from the first.
fn iso_beside([a, b]: [Point2<f64>; 2], by: (f64, f64)) -> Pcurve<f64> {
    let along = (b - a) / (b - a).norm();
    Pcurve::iso_line_for_tests([a.x + by.0, a.y + by.1], [along.x, along.y]).unwrap()
}

/// The halves of `face`'s boundary, in walk order, with the chart points
/// their rows run between in the edge's forward order.
fn halves(body: &Body<f64>, face: FaceKey) -> Vec<(HalfEdgeKey, [Point2<f64>; 2])> {
    let of = |member| match member {
        BoundaryMember::Edge { he, .. } => {
            let row = body.pcurve(he).unwrap();
            let (t0, t1) = row.params();
            Some((he, [t0, t1].map(|t| row.pcurve().eval(t))))
        }
        _ => None,
    };
    body.face(face).unwrap().boundary().filter_map(of).collect()
}

/// `he`'s row stated again as `image`, over the span `[0, end]` or the
/// edge's own, and certified there as any stated image is.
fn restate<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    he: HalfEdgeKey,
    image: &Pcurve<T>,
    end: Option<T>,
) {
    let edge = body.get_half_edge(he).unwrap().edge;
    let curve = body.edge(edge).unwrap().certified().unwrap();
    let (t0, t1) = curve.params();
    let row = geom_brep::PcurveCache::certify_stated_image(
        image,
        (t0, end.unwrap_or(t1)),
        curve.stored_carrier(),
        body.face(face).unwrap().surface().unwrap(),
        band(),
        T::fitted_lane(),
    )
    .unwrap();
    body.pcurves.insert(he, row);
}

/// The end of the line edge between the chart points `a` and `b` of `face`'s
/// net, and that edge, its image the chart's own line between them.
fn side<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    a: (f64, f64),
    b: (f64, f64),
) -> (Point3<T>, EdgeCurveSpec<T>) {
    let chart = body.face(face).unwrap().surface().unwrap();
    let to = chart.eval_at(b.0, b.1);
    let line = EdgeCurveSpec::line_between(chart.eval_at(a.0, a.1), to);
    // The span ends on a point: at `Interval` no trim is read off a net
    // whose edge's end has width yet (its row in the tracker:
    // `the-spline-trim-reads-no-pieces-off-a-straight-diagonal-image-at-interval`).
    let line = EdgeCurveSpec {
        param_end: T::from_f64(line.param_end.hi()),
        ..line
    };
    let image = net(&[a, b], line.param_end);
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(body.get_face(face).unwrap().surface, image),
        ..line
    };
    (to, spec)
}

/// The square tube's wall `v ∈ [0.2, 0.8]`, its whole turn, with a seam on
/// `u = 0`: the edge its loop walks up at `u = 1` and down at `u = 0`.
fn seamed_tube() -> (Body<f64>, FaceKey) {
    let turn = |v: f64| [0.0, 0.125, 0.375, 0.625, 0.875, 1.0].map(|u| (u, v));
    let chart = crate::spline_region::rows::square_tube();
    let (mut body, seed, lone) = seeded(chart, (0.0, 0.2));
    let (_, made) = round(
        &mut body,
        seed,
        &turn(0.2),
        MevSite::Lone { r#loop: lone },
        side,
    );
    let (top, spec) = side(&body, seed, (0.0, 0.2), (0.0, 0.8));
    let seam = body.mev(at_he(made[0].he_plus), top, spec, Tol::witness());
    let site = at_he(seam.unwrap().he_minus);
    // The wall lies on the right of the top's turn, below it.
    let (wall, _) = round(&mut body, seed, &turn(0.8), site, side);
    crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    (body, wall)
}

/// Where an edge grows from the start of `he`, just before it.
fn at_he(he: HalfEdgeKey) -> MevSite {
    MevSite::Fan { he1: he, he2: he }
}

/// A sheet on [`flat`] over the polygon `uv`, with a strut from its third
/// corner to the chart point `tip`: an edge the face uses twice. The
/// strut's two halves, the one that runs to the tip first.
fn strutted_on<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    chart: NurbsSurface<T>,
    uv: &[(f64, f64)],
    tip: (f64, f64),
) -> (Body<T>, FaceKey, [HalfEdgeKey; 2]) {
    let (mut body, face, lone) = seeded(chart, uv[0]);
    let turn = [uv, &uv[..1]].concat();
    let (_, made) = round(&mut body, face, &turn, MevSite::Lone { r#loop: lone }, side);
    let (to, spec) = side(&body, face, uv[2], tip);
    let made = body.mev(at_he(made[2].he_plus), to, spec, Tol::witness());
    let made = made.unwrap();
    crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    (body, face, [made.he_plus, made.he_minus])
}

/// [`strutted_on`] the [`flat`] net at `f64`.
fn strutted(uv: &[(f64, f64)], tip: (f64, f64)) -> (Body<f64>, FaceKey, [HalfEdgeKey; 2]) {
    strutted_on(flat(), uv, tip)
}

/// **Every stop of a spline top moved `δ` off its edges reads `δ`**, over
/// its plane and along it, at rest and turned, within the band and past
/// it; and a cell beside the trim is placed past that error and not
/// within it. Moved along `S_v`, the edge on `y = 0` still lies on the
/// carrier, and its image does not lie on the edge.
///
/// A cell `¼ε` inside the image of the edge on `y = 0` is farther from that
/// edge than its error, and is placed however large the error is: the door
/// reads it against the image it stands `¼ε` from. Moved along `S_v`, the
/// image of the edge on `y = 1` stands `δ` past it, so a cell `1.8·δ` inside
/// that image is `0.8·δ` off the edge, within the error, and not placed.
///
/// Red where an error is the edge's distance from the carrier, a vertex's
/// is left out, the mate's row is read, a stop is read at the band, or the
/// door is placed at the trim's error.
#[test]
fn a_spline_tops_stops_read_how_far_it_was_moved() {
    let eps = band().zero();
    for turn in [false, true] {
        for (how, by) in [("over", [0.0, 0.0, 1.0]), ("along", [0.0, 1.0, 0.0])] {
            for s in [0.0, 0.5, 2.0, 15.0] {
                let what = format!("turned {turn}, {how}, {s}ε");
                let off = s * eps;
                let (body, face) = moved(cube(turn), |_| by.map(|x| x * off));
                let [arcs, vertices] = errors(&body, face);
                assert_eq!((arcs.len(), vertices.len()), (4, 4), "{what}");
                for e in arcs.iter().chain(&vertices) {
                    assert!(
                        matches!(e, StopError::Certified(m)
                            if off * (1.0 - 1e-6) - 1e-15 <= *m && *m <= off * (1.0 + 1e-5) + 1e-13),
                        "{what}: {e:?} for {off:e}"
                    );
                }
                let near = if 0.25 * eps > fine() {
                    CellRegion::Inside
                } else {
                    CellRegion::Undecided
                };
                assert_eq!(region_at(&body, face, 0.25 * eps), near, "{what}: ¼ε in");
                let inside = region_at(&body, face, (4.0 * eps).max(fine()));
                assert_eq!(inside, CellRegion::Inside, "{what}: 4ε in");
                if s > 0.0 && how == "along" {
                    let within = region_at(&body, face, 1.0 - 1.8 * off);
                    assert_eq!(
                        within,
                        CellRegion::Undecided,
                        "{what}: 0.8 of it off its edge"
                    );
                }
            }
        }
    }
}

/// **An error is over the whole span.** One control point of the top's row
/// `v = 0` moved `δ` up: the image leaves its edge by `δ/2` in the middle
/// (the middle control point), or by `δ` at one end. That edge's error
/// holds the farthest sample and is at most `δ`, and the edge across the
/// top, whose row of the net stays, is at rounding.
#[test]
fn an_edges_error_is_over_its_whole_span() {
    let off = 0.8 * band().zero();
    // The net is row-major in `u`: `v = 0` is points 0, 3 and 6.
    for (k, reach) in [(0, off), (3, off / 2.0), (6, off)] {
        let (body, face) = moved(cube(false), |i| [0.0, 0.0, if i == k { off } else { 0.0 }]);
        let read: Vec<(f64, StopError)> = lift_boundary(&body, face, band())
            .into_iter()
            .filter_map(|stop| match stop {
                BoundaryStop::Arc(arc, e) => {
                    let mid = arc
                        .carrier()
                        .eval((arc.span().0 + arc.span().1) * geom_core::Interval::from_f64(0.5));
                    Some((mid.y, e))
                }
                _ => None,
            })
            .map(|(y, e)| (y.hi(), e))
            .collect();
        let of = |at: f64| {
            let mut found = read.iter().filter(|(y, _)| (y - at).abs() < 1e-9);
            found.next().unwrap().1
        };
        assert!(
            matches!(of(0.0), StopError::Certified(m) if reach * (1.0 - 1e-6) <= m
                && m <= off * (1.0 + 1e-6) + 1e-15),
            "control point {k}: {read:?} for {reach:e}"
        );
        assert!(
            matches!(of(1.0), StopError::Certified(m) if m < 1e-15),
            "control point {k}: {read:?} across the top"
        );
    }
}

/// **Where a face's row of an edge is gone, its stops are read at the
/// band**: the edge's, and every vertex's, whose loop has no lift.
#[test]
fn an_edge_with_no_row_is_read_at_the_band() {
    let (mut body, face) = cube(false);
    let outer = body.get_face(face).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        panic!("the top is a cycle")
    };
    body.pcurves.remove(first).unwrap();
    let [arcs, vertices] = errors(&body, face);
    let banded = |of: &[StopError]| of.iter().filter(|e| **e == StopError::Band).count();
    assert_eq!((banded(&arcs), banded(&vertices)), (1, 4));
    assert_eq!(
        region_at(&body, face, 4.0 * band().zero()),
        CellRegion::Undecided
    );
}

/// **A row whose span is not its edge's gives no error.** A row of half
/// the edge, certified over that half, says nothing of the other half: the
/// edge is read at the band.
#[test]
fn a_row_of_part_of_its_edge_gives_no_error() {
    let (mut body, face) = crate::spline_region::rows::sheet(&flat(), &SQUARE);
    let (side, [a, b]) = halves(&body, face)[0];
    let mid = a + (b - a) * 0.5;
    let half = net(&[(a.x, a.y), (mid.x, mid.y)], (mid - a).norm());
    restate(&mut body, face, side, &half, Some((mid - a).norm()));
    let [arcs, _] = errors(&body, face);
    let banded = arcs.iter().filter(|e| **e == StopError::Band).count();
    assert_eq!(banded, 1, "{arcs:?}");
}

/// **A vertex's error holds its joint's meet and both images' ends.** On a
/// square's corner, each case one reading of the joint alone would miss:
/// - an iso row `d` under its edge meeting an iso column `d` beside its
///   own: each image ends `d` from the corner, and they meet `√2·d` from
///   it;
/// - one side's row a net `d` beside its edge, the other's in place: the
///   arriving image ends `d` from the corner at one of its two corners,
///   and the leaving one starts `d` from it at the other. The joint's own
///   point is the leaving image's start, at the corner itself in the
///   first.
#[test]
fn a_vertexs_error_holds_its_joints_meet_and_both_ends() {
    let d = 0.6 * band().zero();
    let reads = |body: &Body<f64>, face, wants: [f64; 4], what: &str| {
        let mut got: Vec<f64> = errors(body, face)[1]
            .iter()
            .map(|e| match e {
                StopError::Certified(m) => *m,
                StopError::Band => panic!("{what}: a vertex with no error"),
            })
            .collect();
        got.sort_by(f64::total_cmp);
        for (got, want) in got.into_iter().zip(wants) {
            assert!(
                want * (1.0 - 1e-6) - 1e-15 <= got && got <= want * (1.0 + 1e-6) + 1e-15,
                "{what}: {got:e} for {want:e}"
            );
        }
    };
    let iso = |body: &mut Body<f64>, face, k: usize, by: (f64, f64)| {
        let (he, ends) = halves(body, face)[k];
        restate(body, face, he, &iso_beside(ends, by), None);
    };
    let sheet = || crate::spline_region::rows::sheet(&flat(), &SQUARE);
    // The half on the line `coordinate = at`.
    let on = |body: &Body<f64>, face, of: fn(Point2<f64>) -> f64, at: f64| {
        let mut found = halves(body, face).into_iter();
        found
            .position(|(_, ends)| ends.iter().all(|p| (of(*p) - at).abs() < 1e-9))
            .unwrap()
    };
    let (mut body, face) = sheet();
    let (row, column) = (
        on(&body, face, |p| p.y, SQUARE[0].1),
        on(&body, face, |p| p.x, SQUARE[1].0),
    );
    iso(&mut body, face, row, (0.0, -d));
    iso(&mut body, face, column, (d, 0.0));
    reads(&body, face, [0.0, d, d, 2.0_f64.sqrt() * d], "iso");

    let (mut body, face) = sheet();
    let (he, [a, b]) = halves(&body, face)[row];
    let beside = net(&[(a.x, a.y - d), (b.x, b.y - d)], (b - a).norm());
    restate(&mut body, face, he, &beside, None);
    reads(&body, face, [0.0, 0.0, d, d], "a net");
}

/// The strut's rows: a square with a corner to grow it from, and its tip.
const SQUARE: [(f64, f64); 4] = [(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8)];
const TIP: (f64, f64) = (0.5, 0.5);

/// **A face that uses an edge twice is placed at the whole band**, so a
/// cell between the edge's two images is never out of the face, which lies
/// on both sides of it. The strut's rows are stated again with the same
/// ends and their middles beside the edge, one of them or both, to either
/// side, or neither; each certifies and the body validates. A cell in the
/// gap reads undecided, at any place across it and along it, and one past
/// the band reads in, on either side.
///
/// Red where such a face is placed at the trim's rounding, as any other.
#[test]
fn a_cell_between_a_struts_two_images_is_not_out() {
    let eps = band().zero();
    // How far each row's middle stands off the edge, in ε.
    for parts in [[0.0, 0.0], [0.6, 0.0], [0.0, 0.3], [0.0, -0.9], [0.9, -0.9]] {
        let what = format!("{parts:?} ε");
        let (mut body, face, strut) = strutted(&SQUARE, TIP);
        let (from, r) = (SQUARE[2], 0.5_f64.sqrt() * eps);
        // The chart point `t` along the strut and `off` ε beside it.
        let beside = |t: f64, off: f64| {
            let of = |a: f64, b: f64, by: f64| a + (b - a) * t + off * by;
            (of(from.0, TIP.0, r), of(from.1, TIP.1, -r))
        };
        let length = (from.0 - TIP.0).hypot(from.1 - TIP.1);
        for (he, off) in strut.into_iter().zip(parts) {
            let lens = net(&[from, beside(0.5, 2.0 * off), TIP], length);
            restate(&mut body, face, he, &lens, None);
        }
        crate::validate::validate(&body).unwrap();
        assert_eq!(crate::pcurves::validate_pcurves(&body, band()).len(), 0);
        for t in [0.25, 0.5] {
            let at = |off: f64| cell_at(&body, face, beside(t, off), 1e-13);
            let [p, q] = parts.map(|off| 4.0 * t * (1.0 - t) * off);
            for share in [0.1, 0.5, 0.9] {
                let got = at(p + (q - p) * share);
                assert_eq!(
                    got,
                    CellRegion::Undecided,
                    "{what}: {t} along, {share} across"
                );
            }
            for off in [-20.0, 20.0] {
                assert_eq!(at(off), CellRegion::Inside, "{what}: {t} along, {off}ε");
            }
        }
    }
}

/// **So at `Interval`**: the same strut, one row's middle `0.6ε` beside the
/// edge, on a body of enclosures.
#[test]
fn a_cell_between_a_struts_two_images_is_not_out_at_interval() {
    use geom_core::scalar_map::Included as _;
    let eps = band().zero();
    let (mut body, face, strut) = strutted_on::<Interval>(flat().included(), &SQUARE, TIP);
    let (from, r) = (SQUARE[2], 0.5_f64.sqrt() * eps);
    let mid = |off: f64| {
        (
            0.5 * (from.0 + TIP.0) + off * r,
            0.5 * (from.1 + TIP.1) - off * r,
        )
    };
    let edge = body.get_half_edge(strut[1]).unwrap().edge;
    let length = body.edge(edge).unwrap().certified().unwrap().params().1;
    let lens = net(&[from, mid(1.2), TIP], length);
    restate(&mut body, face, strut[1], &lens, None);
    let at = |off: f64| {
        let ((u, v), h) = (mid(off), 5e-14);
        cell_region(&body, face, (u - h, u + h), (v - h, v + h), band())
    };
    for share in [0.1, 0.5, 0.9] {
        assert_eq!(at(0.6 * share), CellRegion::Undecided, "{share} across");
    }
    for off in [-20.0, 20.0] {
        assert_eq!(at(off), CellRegion::Inside, "{off}ε");
    }
}

/// **So is a cell between a seam's two images**, a period apart: one row's
/// middle stated `0.9ε` into the tube's chart, where the wall runs at eight
/// metres a unit of `u`; past the band on either side of the seam it reads
/// in. Red as the strut's row is.
#[test]
fn a_cell_between_a_seams_two_images_is_not_out() {
    let (mut body, face) = seamed_tube();
    let eps = band().zero() / 8.0;
    let (he, [a, b]) = halves(&body, face)
        .into_iter()
        .find(|(_, [a, b])| (a.x - b.x).abs() < 1e-9)
        .unwrap();
    let into = if a.x < 0.5 { 0.9 * eps } else { -0.9 * eps };
    let mid = (a.x + 2.0 * into, 0.5 * (a.y + b.y));
    let lens = net(&[(a.x, a.y), mid, (b.x, b.y)], (b.y - a.y).abs());
    restate(&mut body, face, he, &lens, None);
    assert_eq!(crate::pcurves::validate_pcurves(&body, band()).len(), 0);
    for share in [0.1, 0.5, 0.9] {
        let u = (a.x + share * into).clamp(5e-15, 1.0 - 5e-15);
        let got = cell_at(&body, face, (u, 0.5), 1e-14);
        assert_eq!(got, CellRegion::Undecided, "{share} across");
    }
    for u in [15.0 * eps, 1.0 - 15.0 * eps] {
        let got = cell_at(&body, face, (u, 0.5), 1e-14);
        assert_eq!(got, CellRegion::Inside, "past the band, {u}");
    }
}

/// **A cell is placed on its own sheet of the chart.** Two flat sheets that
/// meet along `u = ½` at a few degrees, the face a square of one of them: a
/// cell of the other sheet, half a tolerance from the face in space and off
/// every edge of it, is out, and the cell beside it on the face's sheet is
/// in. The same with the chart moved within the band of its edges.
///
/// Red where the station is placed by a foot in space, which finds the
/// face's sheet.
#[test]
fn a_cell_of_another_sheet_beside_the_face_is_out() {
    let eps = band().zero();
    let (c, s) = (0.5 * 0.04_f64.cos(), 0.5 * 0.04_f64.sin());
    let control = [(c, s), (0.0, 0.0), (c, -s)]
        .into_iter()
        .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
        .collect();
    let creased = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap();
    // The crease is `x = 0`, and the sheets stand `2x·tan` apart at `x`:
    // the face starts along the crease, so a cell this near is beside it.
    let uv = [(0.5, 0.2), (0.9, 0.2), (0.9, 0.8), (0.5, 0.8)];
    let near = 20.0 * eps;
    for off in [0.0, 0.5] {
        let made = crate::spline_region::rows::sheet(&creased, &uv);
        let (body, face) = moved(made, |_| [0.0, off * eps, 0.0]);
        assert_eq!(
            cell_at(&body, face, (0.5 - near, 0.5), 1e-13),
            CellRegion::Outside,
            "{off}ε: the other sheet"
        );
        assert_eq!(
            cell_at(&body, face, (0.5 + near, 0.5), 1e-13),
            CellRegion::Inside,
            "{off}ε: the face's own"
        );
    }
}

/// **A cell across the image of an edge whose row gives no error is not
/// decided.** A square's sides stated as nets, and its chart moved `15ε`
/// along itself: a net's row past the band's zero says nothing of how far
/// off its image lies, and the edge is cleared at the band. A cell four
/// tolerances wide on the image of the lowest side stands clear of that side
/// so, its middle half a tolerance off the image.
///
/// Red where a station is placed at the trim's rounding whatever its stops
/// carry.
#[test]
fn a_cell_on_an_image_with_no_error_is_undecided() {
    let eps = band().zero();
    let (mut body, face) = crate::spline_region::rows::sheet(&flat(), &SQUARE);
    for (he, [a, b]) in halves(&body, face) {
        let image = net(&[(a.x, a.y), (b.x, b.y)], (b - a).norm());
        restate(&mut body, face, he, &image, None);
    }
    let (body, face) = moved((body, face), |_| [0.0, 15.0 * eps, 0.0]);
    let [arcs, _] = errors(&body, face);
    assert_eq!(arcs, [StopError::Band; 4]);
    for off in [-0.5, 0.5] {
        let got = cell_at(&body, face, (0.5, SQUARE[0].1 + off * eps), 4.0 * eps);
        assert_eq!(got, CellRegion::Undecided, "{off}ε off the image");
    }
}

/// **A place beside a trim that is off by its own error reads by its sheet as
/// by its point**: a square whose chart stands half an ε along itself from its
/// edges. On the image of a side and on the edge itself it is on that edge;
/// clear of both it has the side the trim has.
///
/// Red where a place on the trim is dropped, the trim being read as if it had
/// no error.
#[test]
fn a_place_beside_a_trim_off_by_its_error_reads_as_its_point() {
    let eps = band().zero();
    let square = crate::spline_region::rows::sheet(&flat(), &SQUARE);
    let (body, face) = moved(square, |_| [0.0, 0.5 * eps, 0.0]);
    let low = SQUARE[0].1;
    for (off, want) in [
        (0.0, None),
        (-0.5, None),
        (-60.0, Some(false)),
        (60.0, Some(true)),
    ] {
        let at = (0.5, low + off * eps);
        let read = crate::cell_region::station_on_its_sheet(&body, face, at, band());
        assert_eq!(read, station_region(&body, face, at, band()), "{off}ε off");
        match want {
            None => assert!(
                matches!(read, Some(FaceContainment::OnEdge(_))),
                "{off}ε: {read:?}"
            ),
            Some(inside) => {
                let side = if inside {
                    FaceContainment::In
                } else {
                    FaceContainment::Out
                };
                assert_eq!(read, Some(side), "{off}ε off");
            }
        }
    }
}

/// **A station is placed on its own sheet where the carrier crosses itself.**
/// A ruled chart whose profile comes round and crosses its own first side, its
/// trim about the crossing on that side alone. The two places that map to one
/// point of the crossing are in the face and outside it, though the point is in
/// the face, asked of either; also where a stop carries no error.
///
/// Red where such a station is placed as a point in space.
#[test]
fn a_station_on_a_crossing_is_placed_on_its_own_sheet() {
    let profile = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.4, 1.0), (0.5, -1.0)];
    let chart = crate::spline_region::rows::ruled(&profile);
    let trim = crate::spline_region::rows::rect((0.1, 0.9), (0.05, 0.2));
    let (body, face) = crate::spline_region::rows::sheet(&chart, &trim);
    let stored = body.face(face).unwrap().surface().unwrap();
    let certified = lift_boundary(&body, face, band());
    let banded = certified.iter().cloned().map(|stop| match stop {
        BoundaryStop::Vertex(p, _) => BoundaryStop::Vertex(p, StopError::Band),
        BoundaryStop::Arc(e, _) => BoundaryStop::Arc(e, StopError::Band),
        BoundaryStop::Unreadable => BoundaryStop::Unreadable,
    });
    let banded: Vec<_> = banded.collect();
    let (own, other) = ((0.5, 0.25 * 0.45), (0.5, 0.875));
    assert!((chart.eval(own.0, own.1) - chart.eval(other.0, other.1)).norm() < 1e-15);
    for uv in [own, other] {
        let at = station_region(&body, face, uv, band());
        assert_eq!(at, Some(FaceContainment::In), "the point of {uv:?}");
    }
    for stops in [&certified, &banded] {
        for (uv, want) in [(own, CellRegion::Inside), (other, CellRegion::Outside)] {
            let got = witness(&FaceReader::once(&body, face), (stored, stops), uv, band());
            assert_eq!(got, want, "{uv:?}");
        }
    }
}

/// The even-odd side of `q` against the polygon `poly`, and its distance
/// from it.
fn side_of(poly: &[Point2<f64>], q: Point2<f64>) -> (bool, f64) {
    let (mut inside, mut off) = (false, f64::INFINITY);
    for (k, &a) in poly.iter().enumerate() {
        let b = poly[(k + 1) % poly.len()];
        let (e, w) = (b - a, q - a);
        if (a.y >= q.y) != (b.y >= q.y) && a.x + e.x * (w.y / e.y) > q.x {
            inside = !inside;
        }
        let t = if e.norm() > 0.0 {
            (w.dot(e) / e.dot(e)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        off = off.min((w - e * t).norm());
    }
    (inside, off)
}

/// **Every verdict beside a trim is that of the trim as read.** A square on
/// a flat net, each side an iso row, a net, an admitted fit or as it was
/// minted, up to `0.6ε` beside its edge at either end, in turn, so that the
/// joints meet in every mixture. Cells about each corner and the middle of
/// each side, from a two-hundredth of `ε` to `4ε` off: one decided has the
/// side of the polygon the chain runs along, and does not reach it. Plates a
/// metre and nine hundred across, and one far out.
///
/// Red where a cell is decided on the wrong side of an image or across one,
/// and where those within `ε` of the trim are left undecided.
#[test]
fn verdicts_beside_a_trim_are_the_trims_as_read() {
    use crate::pcurves::Lift;
    let eps = band().zero();
    // How far the sides' ends stand beside their edges, in ε.
    let ends = [0.6, -0.4, 0.1, -0.6, 0.3, 0.5, -0.2, 0.0];
    for (size, at) in [(1.0, 0.0), (900.0, 0.0), (10.0, 980.0)] {
        // A coordinate this far out rounds by too much of so small an ε for
        // a row stated beside its edge to certify.
        if size + at > 1.0 && eps < 1e-10 {
            test_utils::vacuity::stood_down(
                "eps is under 1e-10",
                "the verdicts beside a trim on a large plate",
            );
            continue;
        }
        let mut near = 0;
        for turn in 0..4 {
            let what = format!("{size} m at {at}, turn {turn}");
            let net_of = flat();
            let control = net_of.control().iter();
            let control = control.map(|p| Point3::new(at + size * p.x, at + size * p.y, at));
            let knots = net_of.knot_values_u().clone();
            let plate =
                NurbsSurface::new(knots.clone(), knots, control.collect(), vec![1.0; 9]).unwrap();
            let (mut body, face) = crate::spline_region::rows::sheet(&plate, &SQUARE);
            for (k, (he, [a, b])) in halves(&body, face).into_iter().enumerate() {
                let by = |i: usize| ends[(2 * k + 3 * turn + i) % 8] * eps / size;
                let across = if (a.y - b.y).abs() < 1e-9 {
                    geom_core::Vec2::new(0.0, 1.0)
                } else {
                    geom_core::Vec2::new(1.0, 0.0)
                };
                let (p, q) = (a + across * by(0), b + across * by(1));
                let edge = body.get_half_edge(he).unwrap().edge;
                let curve = body.edge(edge).unwrap().certified().unwrap();
                let end = curve.params().1;
                let beside = net(&[(p.x, p.y), (q.x, q.y)], end);
                match (k + turn) % 4 {
                    0 => {
                        let (p, along) = (a + across * by(0), (b - a) / end);
                        let row = Pcurve::iso_line_for_tests([p.x, p.y], [along.x, along.y]);
                        restate(&mut body, face, he, &row.unwrap(), None);
                    }
                    1 => restate(&mut body, face, he, &beside, None),
                    2 => {
                        let Pcurve::General(fit) = beside else {
                            unreachable!("a net")
                        };
                        let row = geom_brep::PcurveCache::admit_fit(
                            (*fit).clone(),
                            0.0,
                            end,
                            curve.stored_carrier(),
                            body.face(face).unwrap().surface().unwrap(),
                            band(),
                            geom_brep::FittedLane::certified(),
                        );
                        body.pcurves.insert(he, row.unwrap());
                    }
                    _ => {}
                }
            }
            let lift = Lift::read_past_placeholders(&body, body.get_face(face).unwrap().outer);
            let lift = lift.unwrap();
            let chain = lift.iter().enumerate().flat_map(|(i, row)| {
                let iso = matches!(row.image.stored_form(), Pcurve::IsoLine { .. });
                let own = row.entry_exit_points();
                if iso {
                    [lift.joint_point(i), lift.exit_point(i)]
                } else {
                    [own.0, own.1]
                }
            });
            let chain: Vec<Point2<f64>> = chain.collect();
            let middles = [(0.5, 0.2), (0.8, 0.5), (0.5, 0.8), (0.2, 0.5)];
            for (u, v) in SQUARE.into_iter().chain(middles) {
                for (reach, dir) in [0.005, 0.05, 0.5, 4.0]
                    .into_iter()
                    .flat_map(|r| [(1.0, 0.7), (-0.7, -1.0)].map(|d| (r * eps / size, d)))
                {
                    let q = Point2::new(u + dir.0 * reach, v + dir.1 * reach);
                    let across = 0.2 * reach;
                    let got = cell_at(&body, face, (q.x, q.y), across);
                    let (inside, off) = side_of(&chain, q);
                    near += usize::from(got != CellRegion::Undecided && off * size < eps);
                    let right = match got {
                        CellRegion::Undecided => true,
                        got => (got == CellRegion::Inside) == inside && off >= 0.5 * across * 0.999,
                    };
                    assert!(right, "{what}, {q:?}, {off:e} off: {got:?}");
                }
            }
        }
        // At a tolerance near the door's rounding none is this close.
        if 0.05 * eps > fine() {
            assert!(near >= 20, "{size} m at {at}: {near} decided within ε");
        }
    }
}

/// **A seam that closes within the band is closed**, however near the trim
/// its face is placed. The face `u ∈ [0.9, 1.1]` of the square tube, its
/// chart's first column moved off its last by part of `ε`: the vertices on
/// the seam are that far off the moved column, and cells on both sides of
/// the seam read in, one across the tube out.
///
/// Red where the closure is decided at the trim's rounding.
#[test]
fn a_seam_that_closes_within_the_band_is_closed() {
    let tube = crate::spline_region::rows::square_tube();
    for share in [0.01, 0.5, 0.9] {
        let off = share * band().zero();
        let made = crate::spline_region::rows::sheet(&tube, &ACROSS);
        // The net is row-major in `u`: its first column is points 0 and 1.
        let (body, face) = moved(made, |k| [0.0, if k < 2 { off } else { 0.0 }, 0.0]);
        let [_, vertices] = errors(&body, face);
        let far = vertices
            .iter()
            .filter(|e| matches!(e, StopError::Certified(m) if off * (1.0 - 1e-6) <= *m))
            .count();
        assert_eq!(far, 2, "{share}ε: {vertices:?}");
        for (u, want) in [
            (0.95, CellRegion::Inside),
            (0.05, CellRegion::Inside),
            (0.5, CellRegion::Outside),
        ] {
            let got = cell_at(&body, face, (u, 0.5), 1e-3);
            assert_eq!(got, want, "{share}ε, u = {u}");
        }
    }
}

/// The face `u ∈ [0.9, 1.1]` of the square tube, across its seam.
const ACROSS: [(f64, f64); 6] = [
    (0.9, 0.2),
    (1.0, 0.2),
    (1.1, 0.2),
    (1.1, 0.8),
    (1.0, 0.8),
    (0.9, 0.8),
];

/// **Across a closed chart's seam** the joint at the seam is read on both
/// sides of it, and every stop of the face `u ∈ [0.9, 1.1]` of the square
/// tube is certified at rounding.
#[test]
fn a_face_across_a_seam_reads_its_joints_on_both_sides() {
    let (body, face) =
        crate::spline_region::rows::sheet(&crate::spline_region::rows::square_tube(), &ACROSS);
    for e in errors(&body, face).iter().flatten() {
        assert!(matches!(e, StopError::Certified(m) if *m < 1e-13), "{e:?}");
    }
}

/// **A range of a chart's cover, taken to its domain**: clipped on an open
/// channel, and on a closed one moved by whole periods onto each end it
/// reaches.
#[test]
fn a_range_of_the_cover_is_taken_to_the_domain() {
    let axis = |closed: bool| Axis {
        domain: (0.0, 1.0),
        period: closed.then(|| geom_core::Interval::from_bounds(1.0, 1.0)),
    };
    let rows: [(bool, (f64, f64), super::Parts); 7] = [
        (false, (0.25, 0.5), vec![(0.25, 0.5)]),
        (false, (-0.5, 0.25), vec![(0.0, 0.25)]),
        (false, (1.25, 1.5), vec![]),
        (true, (2.25, 2.5), vec![(0.25, 0.5)]),
        (true, (-0.75, -0.5), vec![(0.25, 0.5)]),
        (true, (0.75, 1.25), vec![(0.0, 0.25), (0.75, 1.0)]),
        (true, (1.0, 1.0), vec![(0.0, 0.0), (1.0, 1.0)]),
    ];
    for (closed, range, want) in rows {
        let got = axis(closed).within(range).unwrap_or_default();
        // A move rounds outward, so its ends are held to one rounding.
        let near = |a: f64, b: f64| (a - b).abs() < 1e-15;
        assert!(
            got.len() == want.len()
                && got
                    .iter()
                    .zip(&want)
                    .all(|(g, w)| near(g.0, w.0) && near(g.1, w.1)),
            "closed {closed}, {range:?}: {got:?}"
        );
    }
    assert_eq!(axis(true).within((0.25, 1.5)), None, "a whole period");
}

/// **The cuts of a trim are off by less than the least band a place is read
/// clear of it at** ([`crate::cell_region::CHART_ROUNDING`]): on the five
/// charts here, a cubic image's pieces at `f64`, halved as deep as the
/// parity reads one, against the same at `Interval`, in metres by the
/// chart's greatest speed. The charts are hard on it: two hundred rows, the
/// far corner of the session box, a sliver a hundred thousand times as long
/// as it is wide, and all three. It is a measurement of these, and no bound
/// on every chart.
///
/// The place itself is a chart point, which rounds by nothing.
#[test]
fn the_trims_cuts_round_under_the_chart_rounding() {
    use crate::spline_trim::bezier_pieces;
    use geom_core::scalar_map::Reads as _;
    let floor = crate::cell_region::CHART_ROUNDING;
    let clamped = |n: usize, p: usize| {
        let mut k = vec![0.0; p + 1];
        k.extend((1..n - p).map(|i| i as f64 / (n - p) as f64));
        k.extend(vec![1.0; p + 1]);
        KnotVector::clamped(k, p).unwrap()
    };
    for (what, n, at, size) in [
        ("plain", 5, 0.0, [1.0, 1.0]),
        ("two hundred rows", 200, 0.0, [10.0, 1.0]),
        ("far out", 5, 980.0, [10.0, 1.0]),
        ("a sliver", 5, 0.0, [10.0, 1e-4]),
        ("all three", 200, 980.0, [10.0, 1e-4]),
    ] {
        let m = 5;
        let wave = |i: usize, j: usize| ((i * 7 + j * 3) as f64).sin();
        let control = (0..n)
            .flat_map(|i| (0..m).map(move |j| (i, j)))
            .map(|(i, j)| {
                let (x, y) = (i as f64 / (n - 1) as f64, j as f64 / (m - 1) as f64);
                Point3::new(
                    at + size[0] * x,
                    at + size[1] * y,
                    at + 0.1 * size[1] * wave(i, j),
                )
            })
            .collect();
        let weights = (0..n * m).map(|k| 1.0 + 0.3 * wave(k, 1)).collect();
        let net = NurbsSurface::new(clamped(n, 3), clamped(m, 3), control, weights).unwrap();
        let (u, v) = net.read_brackets().stretch_sup();
        let speed = [u, v].map(|s| s.get().hi());
        let image = NurbsCurve2::new(
            clamped(n, 3),
            (0..n)
                .map(|i| Point2::new(i as f64 / (n - 1) as f64, 0.5 + 0.1 * wave(i, 0)))
                .collect(),
            vec![1.0; n],
        )
        .unwrap();
        let zero = Interval::from_bounds(0.0, 0.0);
        let pieces = bezier_pieces(&image, 0.0, 1.0, [0.0; 2]).unwrap();
        let curves = bezier_pieces(&image.read_brackets(), 0.0, 1.0, [zero; 2]).unwrap();
        for near in [0, (pieces.len() - 1) / 2, pieces.len() - 1] {
            let (mut piece, mut curve) = (pieces[near].clone(), curves[near].clone());
            let mut off = 0.0_f64;
            for k in 0..48 {
                let (a, b) = (piece.bbox().unwrap(), curve.bbox().unwrap());
                let side = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs().max((a.1 - b.1).abs());
                off = off.max(side(a.u, b.u) * speed[0] + side(a.v, b.v) * speed[1]);
                let ((a, b), (c, d)) = (piece.halves(), curve.halves());
                (piece, curve) = if k % 3 == 0 { (a, c) } else { (b, d) };
            }
            assert!(
                off < 0.5 * floor,
                "{what}, piece {near}: {off:e} of {floor:e}"
            );
        }
    }
}
