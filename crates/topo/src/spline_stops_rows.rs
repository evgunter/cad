//! **A spline face's stops carry how far its trim is read from them**
//! ([`crate::spline_stops`]), on a unit cube whose top is a spline net,
//! and on a face across a closed chart's seam.

use std::sync::Arc;

use geom::{NurbsCurve2, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Decide, Interval, Point2, Point3, Real, Tol, Vec3};

use super::Axis;
use crate::cell_region::{BoundaryStop, CellRegion, StopError, cell_region, lift_boundary};
use crate::construction::FaceSurface;
use crate::entity::HalfEdgeKey;
use crate::euler::{MefSite, MevSite};
use crate::live::BoundaryMember;
use crate::{Body, FaceKey};

pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The plane `z = 1` over the unit square as a biquadratic net, `x = u`,
/// `y = v`.
pub(crate) fn flat() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = [0.0, 0.5, 1.0]
        .into_iter()
        .flat_map(|x| [0.0, 0.5, 1.0].map(|y| Point3::new(x, y, 1.0)))
        .collect();
    NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
}

/// The unit cube under [`flat`], or that body turned, and its top face.
pub(crate) fn cube(turn: bool) -> (Body<f64>, FaceKey) {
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
pub(crate) fn moved(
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

/// The errors of a face's stops, arcs then vertices, and those of each use
/// of the edges it uses twice.
pub(crate) fn all_errors(body: &Body<f64>, face: FaceKey) -> [Vec<StopError>; 3] {
    let [mut arcs, mut vertices, mut twice] = [const { Vec::new() }; 3];
    for stop in lift_boundary(body, face, band()) {
        match stop {
            BoundaryStop::Arc(_, e) => arcs.push(e),
            BoundaryStop::Vertex(_, e) => vertices.push(e),
            BoundaryStop::Twice(e) => twice.push(e),
            BoundaryStop::Unreadable => panic!("the face resolves"),
        }
    }
    [arcs, vertices, twice]
}

/// [`all_errors`] of a face that uses no edge twice.
pub(crate) fn errors(body: &Body<f64>, face: FaceKey) -> [Vec<StopError>; 2] {
    let [arcs, vertices, twice] = all_errors(body, face);
    assert_eq!(twice, [], "no edge is used twice");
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
    8.0 * geom_core::tolerance::ADMISSION_FLOOR
}

/// The clamped Bézier net through `points` over `[0, end]`.
pub(crate) fn net<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    points: &[(f64, f64)],
    end: T,
) -> Pcurve<T> {
    let p = points.len() - 1;
    let knots = [
        vec![0.0; p + 1],
        vec![end.structure_bracket().unwrap().1; p + 1],
    ]
    .concat();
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
pub(crate) fn iso_beside([a, b]: [Point2<f64>; 2], by: (f64, f64)) -> Pcurve<f64> {
    let along = (b - a) / (b - a).norm();
    Pcurve::iso_line_for_tests([a.x + by.0, a.y + by.1], [along.x, along.y]).unwrap()
}

/// The halves of `face`'s boundary, in walk order, with the chart points
/// their rows run between in the edge's forward order.
pub(crate) fn halves(body: &Body<f64>, face: FaceKey) -> Vec<(HalfEdgeKey, [Point2<f64>; 2])> {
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
pub(crate) fn restate<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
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

/// The line edge between the chart points `a` and `b` of `face`'s net, its
/// image the chart's own line between them.
fn side<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    a: (f64, f64),
    b: (f64, f64),
) -> EdgeCurveSpec<T> {
    let chart = body.face(face).unwrap().surface().unwrap();
    let line = EdgeCurveSpec::line_between(chart.eval_at(a.0, a.1), chart.eval_at(b.0, b.1));
    // The span ends on a point: at `Interval` no trim is read off a net
    // whose edge's end has width yet (its row in the tracker:
    // `the-spline-trim-reads-no-pieces-off-a-straight-diagonal-image-at-interval`).
    let line = EdgeCurveSpec {
        param_end: T::from_f64(line.param_end.structure_bracket().unwrap().1),
        ..line
    };
    let image = net(&[a, b], line.param_end);
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(body.get_face(face).unwrap().surface, image),
        ..line
    }
}

/// A body of one vertex at `at` of `chart`, its face's surface that chart,
/// and where its first edge grows.
pub(crate) fn seeded<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    chart: NurbsSurface<T>,
    at: (f64, f64),
) -> (Body<T>, FaceKey, MevSite) {
    let mut body = Body::<T>::new();
    let from = chart.eval_at(at.0, at.1);
    let seed = body.mvfs(from, geom_brep::FaceSense::ALONG).unwrap();
    let surface = FaceSurface::New {
        surface: Surface::Nurbs(Arc::new(chart)),
        sense: geom_brep::FaceSense::ALONG,
    };
    body.set_face_surface(seed.face, surface).unwrap();
    let site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    (body, seed.face, site)
}

/// The sides of `turn`, grown in `face` from its first point at `site`
/// round to its last, the same point of space, and closed into a new face
/// on their right, `face` keeping their left: the new face, and `face`'s
/// half along each side but the last.
pub(crate) fn round<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    turn: &[(f64, f64)],
    mut site: MevSite,
) -> (FaceKey, Vec<HalfEdgeKey>) {
    let (last, open) = turn.split_last().unwrap();
    let (mut along, mut back) = (Vec::new(), None);
    for pair in open.windows(2) {
        let spec = side(body, face, pair[0], pair[1]);
        let to = body.face(face).unwrap().surface().unwrap();
        let to = to.eval_at(pair[1].0, pair[1].1);
        let grown = body.mev(site, to, spec, Tol::witness()).unwrap();
        let he = grown.he_minus;
        site = MevSite::Fan { he1: he, he2: he };
        along.push(grown.he_plus);
        back = Some(he);
    }
    let ends = MefSite::Chords {
        he1: back.unwrap(),
        he2: along[0],
    };
    let spec = side(body, face, open[open.len() - 1], *last);
    let shared = FaceSurface::Shared {
        key: body.get_face(face).unwrap().surface,
        sense: geom_brep::FaceSense::ALONG,
    };
    let closed = body.mef(ends, spec, shared, Tol::witness()).unwrap();
    (closed.face, along)
}

/// The square tube's wall `v ∈ [0.2, 0.8]`, its whole turn, with a seam on
/// `u = 0`: the edge its loop walks up at `u = 1` and down at `u = 0`.
pub(crate) fn seamed_tube() -> (Body<f64>, FaceKey) {
    let turn = |v: f64| [0.0, 0.125, 0.375, 0.625, 0.875, 1.0].map(|u| (u, v));
    let chart = crate::spline_region::rows::square_tube();
    let top = chart.eval(0.0, 0.8);
    let (mut body, seed, site) = seeded(chart, (0.0, 0.2));
    let (_, along) = round(&mut body, seed, &turn(0.2), site);
    let spec = side(&body, seed, (0.0, 0.2), (0.0, 0.8));
    let up = MevSite::Fan {
        he1: along[0],
        he2: along[0],
    };
    let seam = body.mev(up, top, spec, Tol::witness()).unwrap();
    let site = MevSite::Fan {
        he1: seam.he_minus,
        he2: seam.he_minus,
    };
    // The wall lies on the right of the top's turn, below it.
    let (wall, _) = round(&mut body, seed, &turn(0.8), site);
    crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    (body, wall)
}

/// A sheet on [`flat`] over the polygon `uv`, with a strut from its third
/// corner to the chart point `tip`: an edge the face uses twice. The
/// strut's two halves, the one that runs to the tip first.
pub(crate) fn strutted_on<T: Decide<Value = T> + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    chart: NurbsSurface<T>,
    uv: &[(f64, f64)],
    tip: (f64, f64),
) -> (Body<T>, FaceKey, [HalfEdgeKey; 2]) {
    let to = chart.eval_at(tip.0, tip.1);
    let (mut body, face, site) = seeded(chart, uv[0]);
    let (_, along) = round(&mut body, face, &[uv, &uv[..1]].concat(), site);
    let spec = side(&body, face, uv[2], tip);
    let from = MevSite::Fan {
        he1: along[2],
        he2: along[2],
    };
    let made = body.mev(from, to, spec, Tol::witness()).unwrap();
    crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    (body, face, [made.he_plus, made.he_minus])
}

/// [`strutted_on`] the [`flat`] net at `f64`.
pub(crate) fn strutted(uv: &[(f64, f64)], tip: (f64, f64)) -> (Body<f64>, FaceKey, [HalfEdgeKey; 2]) {
    strutted_on(flat(), uv, tip)
}

/// **Every stop of a spline top moved `δ` off its edges reads `δ`**, over
/// its plane and along it, at rest and turned, within the band and past
/// it; and a cell beside the trim is placed past that error and not
/// within it. Moved along `S_v`, the edge on `y = 0` still lies on the
/// carrier, and its image does not lie on the edge.
///
/// A cell `4ε` off the trim, inside the band, is placed where the error is
/// under `ε`, and one `¼ε` off it only where there is none. Moved `15ε` along `S_v`, the image of
/// the edge on `y = 1` stands `15ε` past it, so a cell `27ε` inside that
/// image is `12ε` off the edge: past the band and within the error, and
/// not placed.
///
/// Red where an error is the edge's distance from the carrier, a vertex's
/// is left out, the mate's row is read, or a stop is read at the band.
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
                let near = if s == 0.0 && 0.25 * eps > fine() {
                    CellRegion::Inside
                } else {
                    CellRegion::Undecided
                };
                assert_eq!(region_at(&body, face, 0.25 * eps), near, "{what}: ¼ε in");
                if s < 1.0 {
                    let inside = region_at(&body, face, (4.0 * eps).max(fine()));
                    assert_eq!(inside, CellRegion::Inside, "{what}: 4ε in");
                } else if s > 10.0 && how == "along" {
                    let within = region_at(&body, face, 1.0 - 27.0 * eps);
                    assert_eq!(within, CellRegion::Undecided, "{what}: 12ε off its edge");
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
                        .0
                        .eval((arc.1.0 + arc.1.1) * geom_core::Interval::from_f64(0.5));
                    Some((mid.y, e))
                }
                _ => None,
            })
            .map(|(y, e)| (geom_core::Bounds::hi(y), e))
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
/// edge is read at the band, whether the face uses it once or twice.
#[test]
fn a_row_of_part_of_its_edge_gives_no_error() {
    let (mut body, face, [_, he]) = strutted(&SQUARE, TIP);
    let (side, [a, b]) = halves(&body, face)[0];
    let half = |a: Point2<f64>, b: Point2<f64>| net(&[(a.x, a.y), (b.x, b.y)], (b - a).norm());
    let mid = a + (b - a) * 0.5;
    restate(&mut body, face, side, &half(a, mid), Some((mid - a).norm()));
    let banded = |e: &StopError| *e == StopError::Band;
    let [arcs, _, twice] = all_errors(&body, face);
    let count = arcs.iter().filter(|e| banded(e)).count();
    assert_eq!(
        (count, twice.iter().any(banded)),
        (1, false),
        "{arcs:?} {twice:?}"
    );

    let (from, tip) = (
        Point2::new(SQUARE[2].0, SQUARE[2].1),
        Point2::new(TIP.0, TIP.1),
    );
    let mid = from + (tip - from) * 0.5;
    restate(
        &mut body,
        face,
        he,
        &half(from, mid),
        Some((mid - from).norm()),
    );
    let [_, _, twice] = all_errors(&body, face);
    let count = twice.iter().filter(|e| banded(e)).count();
    assert_eq!((count, twice.len()), (1, 2), "{twice:?}");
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
pub(crate) const SQUARE: [(f64, f64); 4] = [(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8)];
pub(crate) const TIP: (f64, f64) = (0.5, 0.5);

/// **A cell between the two images of an edge used twice is never out of
/// the face**, which lies on both sides of the edge. The strut's rows are
/// stated again with the same ends and their middles beside the edge, one
/// of them or both, to either side; each certifies and the body validates.
/// A cell in the gap reads undecided, at any place across it and along it,
/// and one past it reads in, on either side.
///
/// Red where the strut's rows' errors are read nowhere, where the better
/// row's is read for both, and where the door is placed well under them.
#[test]
fn a_cell_between_a_struts_two_images_is_not_out() {
    let eps = band().zero();
    // How far each row's middle stands off the edge, in ε.
    for parts in [[0.6, 0.0], [0.0, 0.3], [0.0, 0.6], [0.0, -0.9], [0.9, -0.9]] {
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
        let [_, _, twice] = all_errors(&body, face);
        let mut read = twice.iter().map(|e| match e {
            StopError::Certified(m) => *m,
            StopError::Band => panic!("{what}: a row with no error"),
        });
        let (a, b) = (read.next().unwrap(), read.next().unwrap());
        let worst = eps * f64::max(parts[0].abs(), parts[1].abs());
        assert!(
            worst * (1.0 - 1e-6) - 1e-15 <= a.max(b) && a.max(b) <= 1.2 * worst + 1e-14,
            "{what}: {twice:?}"
        );
        for t in [0.25, 0.5, 0.75] {
            let at = |off: f64| cell_at(&body, face, beside(t, off), 1e-13);
            let [p, q] = parts.map(|off| 4.0 * t * (1.0 - t) * off);
            for share in [0.1, 0.25, 0.5, 0.75, 0.9] {
                assert_eq!(
                    at(p + (q - p) * share),
                    CellRegion::Undecided,
                    "{what}: {t} along, {share} across"
                );
            }
            let past = (4.0 * eps).max(fine()) / eps;
            for off in [-past, past] {
                assert_eq!(at(off), CellRegion::Inside, "{what}: {t} along, past it");
            }
        }
    }
}

/// **So at `Interval`**: the same strut, one row's middle `0.6ε` beside the
/// edge, on a body of enclosures. A cell in the gap is undecided and one
/// `4ε` past the edge reads in.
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
    let past = (4.0 * eps).max(fine()) / eps;
    for off in [-past, past] {
        assert_eq!(at(off), CellRegion::Inside, "{off}ε");
    }
}

/// **So is a cell between a seam's two images**, a period apart: one row's
/// middle stated `0.9ε` into the tube's chart, where the wall runs at eight
/// metres a unit of `u`. Red where the seam's rows' errors are read nowhere.
#[test]
fn a_cell_between_a_seams_two_images_is_not_out() {
    let (mut body, face) = seamed_tube();
    let off = 0.9 * band().zero() / 8.0;
    let (he, [a, b]) = halves(&body, face)
        .into_iter()
        .find(|(_, [a, b])| (a.x - b.x).abs() < 1e-9)
        .unwrap();
    let into = if a.x < 0.5 { off } else { -off };
    let mid = (a.x + 2.0 * into, 0.5 * (a.y + b.y));
    let lens = net(&[(a.x, a.y), mid, (b.x, b.y)], (b.y - a.y).abs());
    restate(&mut body, face, he, &lens, None);
    assert_eq!(crate::pcurves::validate_pcurves(&body, band()).len(), 0);
    for share in [0.1, 0.25, 0.5, 0.75, 0.9] {
        let u = (a.x + share * into).clamp(5e-15, 1.0 - 5e-15);
        let got = cell_at(&body, face, (u, 0.5), 1e-14);
        assert_eq!(got, CellRegion::Undecided, "{share} across");
    }
}

/// **An edge used twice whose rows agree takes no cell from the face**: a
/// strut, and a tube's seam, whose two rows lie a period apart. Its error
/// is carried, at rounding, and a cell across the edge, or the door's
/// least reach beside it, reads in.
///
/// Red where the edge is a stop, is read at the band, or its error is not
/// carried.
#[test]
fn an_edge_used_twice_whose_images_agree_keeps_its_cells() {
    let rounding = |twice: &[StopError]| {
        let small = |e: &StopError| matches!(e, StopError::Certified(m) if *m < 1e-13);
        twice.len() == 2 && twice.iter().all(small)
    };
    let (body, face, _) = strutted(&SQUARE, TIP);
    let [_, _, twice] = all_errors(&body, face);
    assert!(rounding(&twice), "{twice:?}");
    for side in [-1.0, 1.0] {
        let at = (0.65 + side * fine(), 0.65 - side * fine());
        for across in [1e-13, 1e-3] {
            let got = cell_at(&body, face, at, across);
            assert_eq!(got, CellRegion::Inside, "the strut, {side}, {across:e}");
        }
    }
    let (body, face) = seamed_tube();
    let [_, _, twice] = all_errors(&body, face);
    assert!(rounding(&twice), "{twice:?}");
    for u in [1.0 - fine(), fine()] {
        for across in [1e-13, 0.5 * fine()] {
            let got = cell_at(&body, face, (u, 0.5), across);
            assert_eq!(got, CellRegion::Inside, "the seam, {u}, {across:e}");
        }
    }
}

/// **Past the band's top the door is placed at the edge's error.** The
/// chart moved `15ε` along the square's strut's side: its two images agree
/// and stand `15ε` off the edge, so a cell `12ε` off them, past the band
/// and within the error, is undecided, and one `60ε` off them, clear of the edge by
/// twice the error, is in.
#[test]
fn a_strut_past_the_band_is_read_at_its_error() {
    let eps = band().zero();
    let square = [(0.2, 0.2), (0.8, 0.2), (0.8, 0.5), (0.8, 0.8), (0.2, 0.8)];
    let (mut body, face, strut) = strutted(&square, TIP);
    // A net's row gives no error past the band's zero, and a row's does.
    let ends = [square[2], TIP].map(|(u, v)| Point2::new(u, v));
    for he in strut {
        restate(&mut body, face, he, &iso_beside(ends, (0.0, 0.0)), None);
    }
    let (body, face) = moved((body, face), |_| [0.0, 15.0 * eps, 0.0]);
    let at = |off: f64| cell_at(&body, face, (0.65, 0.5 + off * eps), 1e-13);
    for side in [-1.0, 1.0] {
        assert_eq!(at(side * 12.0), CellRegion::Undecided, "{side}: 12ε");
        assert_eq!(at(side * 60.0), CellRegion::Inside, "{side}: 60ε");
    }
}

/// **A joint on a closed chart's seam is read on both its sides however
/// near the chart is to closed.** The face `u ∈ [0.9, 1.1]` of the square
/// tube, its chart's first column moved `2ε` along itself, off its last: past the zero of
/// the band the face is read at, and within one the door may be placed at.
/// The image that leaves the seam is read on the moved column, so the
/// vertices there are `2ε` off it.
///
/// Red where the closure is decided at the band's own zero.
#[test]
fn a_joint_on_a_seam_not_quite_closed_is_read_on_both_sides() {
    let off = 2.0 * band().zero();
    let tube = crate::spline_region::rows::square_tube();
    let made = crate::spline_region::rows::sheet(&tube, &ACROSS);
    // The net is row-major in `u`: its first column is points 0 and 1.
    let shifted = |k: usize| [0.0, if k < 2 { off } else { 0.0 }, 0.0];
    let (body, face) = moved(made, shifted);
    let [_, vertices] = errors(&body, face);
    let far = vertices
        .iter()
        .filter(|e| matches!(e, StopError::Certified(m) if off * (1.0 - 1e-6) <= *m))
        .count();
    assert_eq!(far, 2, "{vertices:?}");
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

/// The farthest a point value lies from an enclosure of what it stands for.
fn off(x: f64, of: geom_core::Interval) -> f64 {
    use geom_core::Bounds as _;
    (x - of.lo()).abs().max((of.hi() - x).abs())
}

/// **What the spline door cuts is off by less than the least band it is
/// placed at** ([`geom_core::tolerance::ADMISSION_FLOOR`]). Each reading it
/// takes at `f64` is taken again at `Interval`, on charts that are hard on
/// it: two hundred rows, the far corner of the session box, a sliver a
/// hundred thousand times as long as it is wide, and all three.
/// - a point's distance from the cell about it, quartered to the finest
///   the carrier's walk reaches;
/// - a cubic image's piece about it, halved as deep as the parity reads
///   one, in metres by the chart's greatest speed.
///
/// The station's own rounding is no part of it: it passes the floor far
/// out in the box, so it is measured at each reading
/// (`cell_region::placement_band`).
#[test]
fn the_doors_rounding_is_under_its_least_band() {
    use crate::spline_trim::{bezier_cells, bezier_pieces};
    use geom_core::Interval;
    use geom_core::scalar_map::Reads as _;
    let floor = geom_core::tolerance::ADMISSION_FLOOR;
    let clamped = |n: usize, p: usize| {
        let mut k = vec![0.0; p + 1];
        k.extend((1..n - p).map(|i| i as f64 / (n - p) as f64));
        k.extend(vec![1.0; p + 1]);
        KnotVector::clamped(k, p).unwrap()
    };
    for (what, rows, at, size) in [
        ("plain", 5, 0.0, [1.0, 1.0]),
        ("two hundred rows", 200, 0.0, [10.0, 1.0]),
        ("far out", 5, 980.0, [10.0, 1.0]),
        ("a sliver", 5, 0.0, [10.0, 1e-4]),
        ("all three", 200, 980.0, [10.0, 1e-4]),
    ] {
        let (n, m) = (rows, 5);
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
        let lifted = net.read_brackets();
        let speed = {
            let (u, v) = lifted.stretch_sup();
            [u, v].map(|s| geom_core::Bounds::hi(s.get()))
        };
        let image = geom::NurbsCurve2::new(
            clamped(n, 3),
            (0..n)
                .map(|i| {
                    let x = i as f64 / (n - 1) as f64;
                    geom_core::Point2::new(x, 0.5 + 0.1 * wave(i, 0))
                })
                .collect(),
            vec![1.0; n],
        )
        .unwrap();
        let (cells, exact) = (bezier_cells(&net).unwrap(), bezier_cells(&lifted).unwrap());
        for uv in [(0.0, 0.0), (0.37, 0.61), (0.913, 0.05), (1.0, 1.0)] {
            let q = net.eval(uv.0, uv.1);
            let holds = |r: crate::spline_trim::Rect| {
                (r.u.0..=r.u.1).contains(&uv.0) && (r.v.0..=r.v.1).contains(&uv.1)
            };
            let k = cells.iter().position(|c| holds(c.rect)).unwrap();
            let (mut cell, mut held) = (cells[k].clone(), exact[k].clone());
            // A point a little off the cell, so that its distance is read.
            let from = q + Vec3::new(1e-9, -1e-9, 1e-9);
            let far = from.map(|x| Interval::from_bounds(x, x));
            let mut carrier = 0.0_f64;
            while cell.extent() > 0.5 * floor {
                carrier = carrier.max(off(cell.floor(from).value(), held.floor(far).value()));
                let ((a, b), (c, d)) = cell.quartered();
                let ((x, y), (z, w)) = held.quartered();
                let (next, below) = [(a, x), (b, y), (c, z), (d, w)]
                    .into_iter()
                    .find(|(c, _)| holds(c.rect))
                    .unwrap();
                if next.extent() >= cell.extent() {
                    break;
                }
                (cell, held) = (next, below);
            }
            let zero = Interval::from_bounds(0.0, 0.0);
            let pieces = bezier_pieces(&image, 0.0, 1.0, [0.0; 2]).unwrap();
            let curves = bezier_pieces(&image.read_brackets(), 0.0, 1.0, [zero; 2]).unwrap();
            let near = (uv.0 * (pieces.len() - 1) as f64) as usize;
            let (mut piece, mut curve) = (pieces[near].clone(), curves[near].clone());
            let mut trim = 0.0_f64;
            for k in 0..48 {
                let (a, b) = (piece.bbox().unwrap(), curve.bbox().unwrap());
                let side = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs().max((a.1 - b.1).abs());
                trim = trim.max(side(a.u, b.u) * speed[0] + side(a.v, b.v) * speed[1]);
                let ((a, b), (c, d)) = (piece.halves(), curve.halves());
                (piece, curve) = if k % 3 == 0 { (a, c) } else { (b, d) };
            }
            assert!(
                carrier + trim < 0.5 * floor,
                "{what} {uv:?}: a cell {carrier:e}, the trim {trim:e}, of {floor:e}"
            );
        }
    }
}
