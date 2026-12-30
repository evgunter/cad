//! **A touch of two faces along a line or a circle is bounded by a record
//! at each of its ends** (`crates/topo/README.md` C3). Two bodies touch
//! along the curve, and the result gate ([`topo::finish`]) is handed the
//! records of the touch, all of them or all but one.
//!
//! The rows of the gate alone run at `f64` and at `Interval`, those of an
//! operation's own records at `f64`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::interval::Interval;
use geom_core::{Affine3, Band, Bounds, Decide, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::Revolution;
use sweep::test_support::{ball_poled_y, corners, extruded, revolved_about_y_at, sketch_from_axes};
use topo::{
    AtRestBody, AtRestPolicy, Body, BooleanResult, Built, Cell, CensusContact, ContactKind,
    ContactRecords, EdgeKey, FaceKey, ValidationError,
};

test_utils::gated_to![
    "crates/topo/src/line_runs.rs",
    "crates/topo/src/census/touch_ends.rs",
    "crates/topo/src/contact_records.rs",
    "crates/topo/src/splitting/finish.rs",
    "crates/geom-brep/src/curve_pair/span.rs",
];

fn tol() -> Tol {
    Tol::witness()
}

/// A scalar whose bodies finish at rest.
trait Lane: Decide + Bounds + AtRestPolicy<Finished = AtRestBody<Self>> {}
impl<T: Decide + Bounds + AtRestPolicy<Finished = AtRestBody<T>>> Lane for T {}

fn done<T: Lane>(body: Body<T>) -> AtRestBody<T> {
    topo::finish(Built::of(body), tol()).unwrap()
}

/// The circle about `(x, y)`, its two vertices at the angles `seam` and
/// `seam + π`.
fn circle<T: Lane>((x, y): (f64, f64), r: f64, seam: f64) -> ProfileLoop<T> {
    let (s, c) = seam.sin_cos();
    let at = |k: f64| Point2::new(T::from_f64(x + k * r * c), T::from_f64(y + k * r * s));
    bulge_loop(vec![(at(1.0), T::one()), (at(-1.0), T::one())])
}

/// The plate `[−1, 1] × [−0.5, 0.5]`, its top the plane `z = 0`, less
/// `holes` through it.
fn plate<T: Lane>(holes: &[ProfileLoop<T>]) -> AtRestBody<T> {
    let rim = corners(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
    let mut loops = vec![bulge_loop(rim)];
    loops.extend(holes.iter().cloned());
    let foot = Point3::new(T::zero(), T::zero(), T::from_f64(-0.3));
    let plane = SketchPlane::xy_at(foot);
    done(extruded(plane, loops, T::from_f64(0.3), tol()))
}

/// The rod `r = 0.25` along `x` from `x0` to `x1`, touching `z = 0` along
/// `y = 0`, inside one of its wall's two faces.
fn rod<T: Lane>(x0: f64, x1: f64) -> AtRestBody<T> {
    let at = Point3::new(T::from_f64(x0), T::zero(), T::zero());
    let plane = sketch_from_axes(at, Vec3::unit_y(), Vec3::unit_z(), tol());
    let round = circle((0.0, 0.25), 0.25, 0.7);
    done(extruded(plane, vec![round], T::from_f64(x1 - x0), tol()))
}

/// What the gate says of `body` handed `records`: `Ok` with where it finds
/// an end of the faces' touch with no record, or every finding where one is
/// of anything but a missing record. An edge that lies along the touch has
/// bounds of its own, which want the same records and are not listed.
fn unrecorded_at<T: Lane>(
    body: &Body<T>,
    records: ContactRecords,
) -> Result<Vec<String>, Vec<ValidationError>> {
    let Err(refused) = topo::finish(Built::of(body.clone()).recording(records), tol()) else {
        return Ok(vec![]);
    };
    let mut ends = Vec::new();
    for finding in refused.as_slice() {
        match finding {
            ValidationError::UnrecordedContact {
                contact, witness, ..
            } => match contact {
                CensusContact::FaceFaceTangentEnd { .. } => ends.push(witness.clone()),
                CensusContact::EdgeFaceOverlap { .. } => {}
                _ => return Err(refused.as_slice().to_vec()),
            },
            _ => return Err(refused.as_slice().to_vec()),
        }
    }
    Ok(ends)
}

/// [`unrecorded_at`], counted.
fn unrecorded_ends<T: Lane>(
    body: &Body<T>,
    records: ContactRecords,
) -> Result<usize, Vec<ValidationError>> {
    unrecorded_at(body, records).map(|at| at.len())
}

/// The body of a union that builds.
fn united<T: Lane>(what: &str, a: &AtRestBody<T>, b: &AtRestBody<T>) -> AtRestBody<T> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(united)) => united.body.clone(),
        got => panic!("{what}: {got:?}"),
    }
}

/// `body`'s records less those `of` picks.
fn less<T: Lane>(body: &AtRestBody<T>, of: impl Fn(ContactKind) -> bool) -> ContactRecords {
    let rows = body.records().rows().iter();
    rows.filter(|r| !of(r.kind())).cloned().collect()
}

/// The `x` a finding's place starts with (its lower bound at `Interval`).
fn x_of(place: &str) -> f64 {
    let number = |c: char| c.is_ascii_digit() || "+-.e".contains(c);
    let mut words = place.split(|c| !number(c));
    words.find_map(|w| w.parse().ok()).expect("a coordinate")
}

/// Whether both cells of `record` pass `x`, by their vertices: a face
/// passes every one.
fn stands_at<T: Lane>(body: &Body<T>, record: ContactKind, x: f64) -> bool {
    let spans = |vertices: Vec<topo::VertexKey>| {
        let at = |v| body.vertex_points().find(|&(w, _)| w == v).unwrap().1.x;
        let xs: Vec<f64> = vertices.into_iter().map(|v| read(at(v))).collect();
        let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        lo - 1e-3 < x && x < hi + 1e-3
    };
    let edge = |e| {
        body.edge_vertices(e)
            .map(|(a, b)| spans(vec![a, b]))
            .unwrap()
    };
    match record {
        ContactKind::VertexVertex(v, w) => spans(vec![v]) && spans(vec![w]),
        ContactKind::VertexEdge(v, e) => spans(vec![v]) && edge(e),
        ContactKind::VertexFace(v, _) => spans(vec![v]),
        ContactKind::EdgeEdge(e, g) => edge(e) && edge(g),
        ContactKind::EdgeFace(e, _) => edge(e),
        ContactKind::FaceFace(..) => true,
    }
}

/// **Each end of a rod's touch on a plate needs its record**, and a union
/// writes them all: the rod's ends inside the plate's top, where its caps'
/// rims touch it mid-edge; flush with the plate's sides, where the rims
/// touch the plate's edges; and a hole through the plate that parts the
/// touch in two, crossing the line at its sides or its corners, with one
/// side along the line, or with one corner on it. Finished again with every
/// record but one, each body refuses on the one end that lost its record,
/// and with the faces' record alone on every end.
///
/// Mutants, each red: the ends not asked; an end asked only where the whole
/// touch ends, over a hole; the cells of one face alone read; an end that
/// two pieces share asked twice, past a hole's corner.
fn each_end_of_a_rods_touch_needs_its_record<T: Lane>() {
    let square = |pts: &[(f64, f64)]| vec![bulge_loop(corners::<T>(pts))];
    let across = square(&[(-0.2, -0.15), (0.2, -0.15), (0.2, 0.2), (-0.2, 0.2)]);
    let diamond = square(&[(-0.2, 0.0), (0.0, -0.2), (0.2, 0.0), (0.0, 0.2)]);
    let beside = square(&[(-0.2, 0.0), (0.2, 0.0), (0.2, 0.2), (-0.2, 0.2)]);
    let corner = square(&[(0.0, 0.0), (0.2, 0.2), (0.0, 0.4), (-0.2, 0.2)]);
    let inside = (-0.6, 0.6);
    for (what, holes, (x0, x1), ends) in [
        ("inside the top", vec![], inside, 2),
        ("flush with the sides", vec![], (-1.0, 1.0), 2),
        ("over a hole's sides", across, inside, 4),
        ("over a hole's corners", diamond, inside, 4),
        ("along a hole's side", beside, inside, 4),
        ("past a hole's corner", corner, inside, 3),
    ] {
        let got = topo::union(&plate::<T>(&holes), &rod(x0, x1), tol());
        let Ok(BooleanResult::Body(united)) = got else {
            panic!("{what}: {got:?}");
        };
        let body = united.body.clone().into_body();
        let rows = united.contacts().rows();
        let of_faces =
            |r: &&topo::Cited<topo::Contact>| matches!(r.kind(), ContactKind::FaceFace(..));
        assert_eq!(rows.iter().filter(of_faces).count(), 1, "{what}: {rows:?}");
        let faces: ContactRecords = rows.iter().filter(of_faces).cloned().collect();
        assert_eq!(unrecorded_ends(&body, faces), Ok(ends), "{what}: no end's");
        let every = unrecorded_at(&body, rows.iter().filter(of_faces).cloned().collect()).unwrap();
        let mut bounding = Vec::new();
        for (i, lost) in rows.iter().enumerate().filter(|(_, r)| !of_faces(r)) {
            let kept = rows.iter().enumerate().filter(|&(j, _)| j != i);
            let kept: ContactRecords = kept.map(|(_, r)| r.clone()).collect();
            let found = unrecorded_at(&body, kept);
            // The side along the line bounds nothing: it lies beside the
            // touch, between two of its ends.
            let found = found.unwrap_or_else(|e| panic!("{what}, less {lost:?}: {e:?}"));
            assert!(found.len() < 2, "{what}, less {lost:?}: {found:?}");
            for at in &found {
                let here = stands_at(&body, lost.kind(), x_of(at));
                assert!(here, "{what}, less {lost:?}: refused at {at}, not there");
            }
            bounding.extend(found);
        }
        // Each end is the one some record's loss leaves, and no other's.
        let sorted = |mut at: Vec<String>| {
            at.sort();
            at
        };
        assert_eq!(
            sorted(bounding),
            sorted(every),
            "{what}: one record to an end"
        );
    }
}

/// Two bodies in one, and the second's faces in its keys.
fn beside<T: Lane>(a: &Body<T>, b: &Body<T>) -> Body<T> {
    let mut body = a.clone();
    topo::graft_disjoint(&mut body, b).unwrap();
    body
}

fn records<T: Lane>(
    body: &Body<T>,
    pairs: impl IntoIterator<Item = (Cell, Cell)>,
) -> ContactRecords {
    topo::test_support::records(body, pairs)
}

fn face_of<T: Lane>(body: &Body<T>, of: impl Fn(&geom::Surface<T>) -> bool) -> FaceKey {
    let mut found = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| of(body.face_surface(f).unwrap()));
    let face = found.next().expect("a face of that carrier");
    assert!(found.next().is_none(), "one face of that carrier");
    face
}

/// A number a fixture is told apart by.
fn read<T: Lane>(x: T) -> f64 {
    let (lo, hi) = x.ends().unwrap().pair();
    0.5 * (lo + hi)
}

/// The edge whose span has its middle at `p`.
fn mid_at<T: Lane>(body: &Body<T>, p: [f64; 3]) -> EdgeKey {
    let p = Point3::new(T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[2]));
    let mut found = body.edges().map(|(e, _)| e).filter(|&e| {
        let curve = body.stored_curve(e).unwrap();
        let (a, b) = curve.params();
        let mid = curve.carrier().eval((a + b) * T::from_f64(0.5));
        read((mid - p).norm()) < 1e-9
    });
    found.next().expect("an edge with its middle there")
}

/// **A touch round a whole circle has no end, and round part of one it has
/// two.** A ball in the bore of a tube of its own radius touches it round
/// its equator. The whole tube's seam crosses the circle and bounds
/// nothing, nor does the ball's, on the tube's or turned from it, so the
/// faces' record finishes alone. A half tube's bore ends at
/// two rulings, each touching the ball where it crosses the circle, one of
/// them on the ball's own seam: the faces' record alone refuses on both
/// ends, and finishes with the records of the one ruling with the seam and
/// the other with the ball.
///
/// Mutants, each red: a seam read as an end, with the ball turned; a circle
/// taken to close whatever the faces hold, half a tube.
fn a_ball_in_a_tube_is_bounded_where_the_bore_ends<T: Lane>() {
    for (what, turn, spin, ends) in [
        ("a whole tube", Revolution::Full, 0.0, 0),
        ("a whole tube, the ball turned", Revolution::Full, 0.9, 0),
        ("half a tube", Revolution::Partial(T::from_f64(PI)), 0.0, 2),
    ] {
        let ball = ball_poled_y(T::from_f64(0.2), Vec3::zero(), tol());
        let spin =
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), T::from_f64(spin));
        let ball = topo::transform_rigid(&ball, &geom_core::test_support::rigid(&spin, tol()));
        let ball = ball.unwrap();
        let wall = corners::<T>(&[(0.2, -1.0), (0.5, -1.0), (0.5, 0.5), (0.2, 0.5)]);
        let body = beside(&revolved_about_y_at(wall, turn, tol()), &ball);
        let sphere = face_of(&body, |s| matches!(s, geom::Surface::Sphere { .. }));
        let bore = face_of(&body, |s| match s {
            geom::Surface::Cylinder { radius, .. } => read(radius.get()) < 0.3,
            _ => false,
        });
        let faces = (Cell::Face(bore), Cell::Face(sphere));
        let alone = unrecorded_ends(&body, records(&body, [faces]));
        assert_eq!(alone, Ok(ends), "{what}: the faces' record alone");
        if ends == 0 {
            continue;
        }
        let ruling = |x| Cell::Edge(mid_at(&body, [x, -0.25, 0.0]));
        let seam = Cell::Edge(mid_at(&body, [0.2, 0.0, 0.0]));
        let all = [(ruling(0.2), seam), (ruling(-0.2), Cell::Face(sphere))];
        let all = records(&body, all.into_iter().chain([faces]));
        assert_eq!(unrecorded_ends(&body, all), Ok(0), "{what}: every record");
    }
}

/// **An end that reads in band refuses undecided**, whatever records are
/// beside it: the rod runs past the plate's side by three times the zero
/// band, so where the touch ends, at the side or at the rod's cap, is in
/// band.
///
/// Mutant: two cuts in band of each other read as one, red.
fn an_end_in_band_refuses_undecided<T: Lane>() {
    let past = 3.0 * Band::linear(tol()).unwrap().zero();
    let body = beside(&plate::<T>(&[]), &rod(-0.6, 1.0 + past));
    let holds = |f, p| {
        let band = Band::linear(tol()).unwrap();
        let read = topo::test_support::face_holds(&body, f, p, band);
        matches!(read, Ok(Some(topo::FaceContainment::In)))
    };
    let at = Point3::new(T::zero(), T::zero(), T::zero());
    let on: Vec<_> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| holds(f, at))
        .collect();
    let [top, wall] = on[..] else {
        panic!("two faces hold the line's middle: {on:?}");
    };
    let faces = records(&body, [(Cell::Face(top), Cell::Face(wall))]);
    let found = unrecorded_ends(&body, faces).expect_err("an end in band");
    let undecided = |e: &ValidationError| matches!(e, ValidationError::CensusEscalated { .. });
    assert!(found.iter().any(undecided), "{found:?}");
}

#[test]
fn each_end_of_a_rods_touch_needs_its_record_at_f64() {
    each_end_of_a_rods_touch_needs_its_record::<f64>();
}

#[test]
fn each_end_of_a_rods_touch_needs_its_record_at_interval() {
    each_end_of_a_rods_touch_needs_its_record::<Interval>();
}

#[test]
fn a_ball_in_a_tube_is_bounded_where_the_bore_ends_at_f64() {
    a_ball_in_a_tube_is_bounded_where_the_bore_ends::<f64>();
}

#[test]
fn a_ball_in_a_tube_is_bounded_where_the_bore_ends_at_interval() {
    a_ball_in_a_tube_is_bounded_where_the_bore_ends::<Interval>();
}

#[test]
fn an_end_in_band_refuses_undecided_at_f64() {
    an_end_in_band_refuses_undecided::<f64>();
}

#[test]
fn an_end_in_band_refuses_undecided_at_interval() {
    an_end_in_band_refuses_undecided::<Interval>();
}

/// The plate of `outline`, its top the plane `z = 0`, less `holes`.
fn slab(outline: &[(f64, f64)], holes: &[&[(f64, f64)]]) -> AtRestBody<f64> {
    let loops = core::iter::once(&outline).chain(holes);
    let loops = loops.map(|pts| bulge_loop(corners(pts))).collect();
    let foot = SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.3));
    done(extruded(foot, loops, 0.3, tol()))
}

/// How far from the line `y = 0` the rod's wall stands the zero band off the
/// plane `z = 0`: `y²/2r` there.
fn flat() -> f64 {
    (2.0 * 0.25 * tol().eps()).sqrt()
}

/// A body refuses nothing finished again with the records it holds, and
/// refuses its touch's end without the one `of` picks.
fn holds_its_end(what: &str, body: &AtRestBody<f64>, of: impl Fn(ContactKind) -> bool) {
    let again = Built::of(body.clone().into_body()).recording(body.records().clone());
    assert!(topo::finish(again, tol()).is_ok(), "{what}: finished again");
    let kept = less(body, &of);
    let lost = body.records().rows().len() - kept.rows().len();
    assert_eq!(lost, 1, "{what}: {:?}", body.records().rows());
    let found = unrecorded_ends(&body.clone().into_body(), kept);
    assert!(matches!(found, Ok(1 | 2)), "{what}, less it: {found:?}");
}

/// The plate that comes to a corner at `(x, y)`, its sides there running back
/// by `back`.
fn tip((x, y): (f64, f64), back: f64) -> AtRestBody<f64> {
    let (lo, hi) = ((x - back, -0.5), (x - back, 0.5));
    slab(&[(-1.0, -0.5), lo, (x, y), hi, (-1.0, 0.5)], &[])
}

/// Whether a record is of a vertex on an edge.
fn on_an_edge(record: ContactKind) -> bool {
    matches!(record, ContactKind::VertexEdge(..))
}

/// **A union whose rod stops flush with a corner beside its line finishes.**
/// The corner is nearer the line than the rod's wall leaves the band, so it
/// is recorded on the cap's rim, an edge of the wall and not the wall, though
/// the line ends beside it, on an edge of the corner.
///
/// Mutant: a record on an edge of the face read as none of the face, red.
#[test]
fn a_union_flush_with_a_corner_beside_the_line_finishes() {
    for off in [0.1, 0.3, 0.9] {
        let what = format!("a corner {off} of the way out of the band");
        let body = united(&what, &tip((0.2, off * flat()), 0.2), &rod(-0.6, 0.2));
        holds_its_end(&what, &body, on_an_edge);
    }
}

/// **A union whose rod starts at a step's corner beside its line
/// finishes.** The touch runs only from the cap to the step's next side, and
/// both of its ends are bounded by the corner's one record on the cap's rim.
///
/// Mutant: an edge's meetings with the other face's boundary not read, red.
#[test]
fn a_union_from_a_steps_corner_beside_the_line_finishes() {
    for off in [0.1, 0.9] {
        let what = format!("a step {off} of the way out of the band");
        let y = -off * flat();
        let step = [(0.2, -0.5), (0.2, y), (0.4, y), (0.6, 0.5)];
        let step = [&[(-1.0, -0.5)], &step[..], &[(-1.0, 0.5)]].concat();
        let body = united(&what, &slab(&step, &[]), &rod(0.4, 1.2));
        holds_its_end(&what, &body, on_an_edge);
    }
}

/// **A union finishes however an edge leaves the end of its touch.** The
/// line is read as far as the two faces' extents meet, which is where a
/// corner of the plate stands:
///
/// - the corner is steep and past the band of the line, which crosses one of
///   its edges in band of there;
/// - the corner is on the line, at the rod's end, and its next edge leaves
///   the line so slowly that it is in band of it just past there.
///
/// Mutants, each red: the line read no further than the extents; the two sides
/// of a corner on it not read each alone.
#[test]
fn a_union_finishes_however_an_edge_leaves_the_end_of_its_touch() {
    for off in [20.0, 50.0] {
        let what = format!("a steep corner {off} eps off the line");
        let corner = tip((0.2, -off * tol().eps()), 0.1);
        let body = united(&what, &corner, &rod(-0.6, 0.6));
        holds_its_end(&what, &body, |r| matches!(r, ContactKind::VertexFace(..)));
    }
    let slow = [(0.2, -0.5), (0.2, 0.0), (0.5, 0.05), (0.6, 0.5)];
    let slow = [&[(-1.0, -0.5)], &slow[..], &[(-1.0, 0.5)]].concat();
    let body = united("a slow edge", &slab(&slow, &[]), &rod(-1.2, 0.2));
    holds_its_end("a slow edge", &body, on_an_edge);
}

/// **A split records the end that it cuts a touch at.** A hole's long side
/// runs along the rod's line, a hair off it, and the plane crosses that side
/// inside the wall's band. So the plate's new edge ends on the rod's new rim
/// before it reaches the line, and the two cross nowhere: the record is of
/// the new edge's vertex on the rim.
///
/// Mutants, each red: an end that the cut made given no record; the pair of
/// cells there recorded before it is restated at the end that owns it.
#[test]
fn a_split_across_a_side_beside_the_line_records_the_end_it_makes() {
    let rim = [(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    let (from, to) = (-0.27785, 0.0512);
    let hole = [(from, 7.0 * flat()), (to, 0.0), (to, 0.1), (from, 0.1)];
    let body = united("hole", &slab(&rim, &[&hole]), &rod(-0.6, 0.6));
    let at = Point3::new(0.013, 0.0, 0.0);
    let plane = topo::test_support::split_plane(at, Vec3::new(1.0, 0.2, 0.0), tol());
    let parts = topo::split(&body, &plane, tol()).unwrap();
    for (what, part) in [("above", &parts.above), ("below", &parts.below)] {
        let part = part.body().expect("both sides hold material");
        let cut_corner = |r| match r {
            ContactKind::VertexEdge(v, _) => {
                let p = part.vertex_points().find(|&(w, _)| w == v).unwrap().1;
                (p.x - 0.013).abs() < 1e-3
            }
            _ => false,
        };
        holds_its_end(what, part, cut_corner);
    }
}

/// **A plane a hair off a rod's end, where the rod ends over a hole, leaves the
/// touch elsewhere read.** The wall's new edge runs above the whole touch and
/// is undecided against the line at the rod's end alone.
///
/// Mutant: what an edge leaves undecided taken along its whole length, red.
#[test]
fn a_split_beside_a_rods_end_over_a_hole_finishes() {
    let rim = [(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    let hole = [(-0.3, -0.1), (0.3, -0.1), (0.35, 0.1), (-0.25, 0.1)];
    let body = united("hole", &slab(&rim, &[&hole]), &rod(-0.6, 0.0));
    let at = Point3::new(5.5 * tol().eps(), 0.0, 0.0);
    let plane = topo::test_support::split_plane(at, Vec3::new(0.2, 1.0, 0.0), tol());
    let parts = topo::split(&body, &plane, tol()).unwrap();
    for (what, part) in [("above", &parts.above), ("below", &parts.below)] {
        part.body().unwrap_or_else(|| panic!("nothing {what}"));
    }
}

/// `body` split by the plane through `(x, y)` whose normal is `normal` in the
/// plate's own plane: each side holds material, and finishes again with the
/// records it holds.
fn cut_in_two(what: &str, body: &AtRestBody<f64>, (x, y): (f64, f64), normal: (f64, f64)) {
    let at = Point3::new(x, y, 0.0);
    let normal = Vec3::new(normal.0, normal.1, 0.0);
    let plane = topo::test_support::split_plane(at, normal, tol());
    let parts = topo::split(body, &plane, tol()).unwrap_or_else(|why| panic!("{what}: {why:?}"));
    for (side, part) in [("above", &parts.above), ("below", &parts.below)] {
        let part = part
            .body()
            .unwrap_or_else(|| panic!("{what}: nothing {side}"));
        let again = Built::of(part.clone().into_body()).recording(part.records().clone());
        assert!(topo::finish(again, tol()).is_ok(), "{what}, {side}");
    }
}

/// **No end is asked for where nothing crosses the line.** A plane through a
/// rod's end, over a slanted hole, leaves a long edge in band of the line at
/// that end alone. How far along the line the edge runs is no end of the touch.
///
/// Mutant: what an edge leaves undecided taken along its whole length, red.
#[test]
fn a_split_through_a_rods_end_over_a_slanted_hole_finishes() {
    let rim = [(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    let hole = [(-0.3, -0.1), (1e-5, -0.1), (0.05001, 0.1), (-0.25, 0.1)];
    let body = united("hole", &slab(&rim, &[&hole]), &rod(0.0, 0.7));
    for x in [-1.2, 0.0, 0.9] {
        for normal in [(1.0, 1.0), (1.0, -1.0), (0.2, 1.0)] {
            let what = format!("{x} eps from the end across {normal:?}");
            cut_in_two(&what, &body, (x * tol().eps(), 0.0), normal);
        }
    }
}

/// **A split records an end that its operand stated by an edge's far corner.**
/// A plate comes to a corner beside the line, where the rod stops, and the
/// corner's one record states the end where its side crosses the line. A plane
/// between the two takes the corner to one side and leaves the end on the
/// other, which holds a record of its own there.
///
/// Mutant: an end that the operand stated given no record, red.
#[test]
fn a_split_between_an_end_and_the_corner_that_states_it_records_the_end() {
    for off in [0.3, 0.9] {
        for side in [1.0, -1.0] {
            let y = side * off * flat();
            let notch = [(0.4, -0.5), (0.2, y), (0.4, 0.5)];
            let notch = [&[(-1.0, -0.5)], &notch[..], &[(-1.0, 0.5)]].concat();
            let body = united("notch", &slab(&notch, &[]), &rod(0.2, 1.2));
            for part in [0.2, 0.5, 0.8] {
                let what = format!("a corner at {y:e}, split {part} of the way to it");
                cut_in_two(&what, &body, (0.2, part * y), (-side, 1.0));
            }
        }
    }
}

/// **A side that meets the split's own edge at a slant keeps to the wall as far
/// as their corner**, though the middle of the way there is in band of that
/// edge: the end it starts from stands clear of it. Where the way is so short
/// that none of it does, no gap in it is told from the band.
///
/// Mutants, each red: the way read at its middle alone; a way too short to read
/// refused.
#[test]
fn a_split_that_an_ends_edge_meets_at_a_slant_finishes() {
    for (off, part, side) in [
        (224.0, 0.5, 1.0),
        (224.0, 0.5, -1.0),
        (70.7, 1.5, 1.0),
        (70.7, 1.5, -1.0),
    ] {
        let y = side * off * tol().eps();
        let notch = [(0.4, -0.5), (0.2, y), (0.4, 0.5)];
        let notch = [&[(-1.0, -0.5)], &notch[..], &[(-1.0, 0.5)]].concat();
        let body = united("notch", &slab(&notch, &[]), &rod(0.2, 1.2));
        let what = format!("a corner at {y:e}");
        cut_in_two(&what, &body, (0.2, part * y), (side, 1.0));
    }
}

/// **A split that ends a touch where a side already lies along it records the
/// end**: the plate's side leaves a corner on the line so slowly that the cut,
/// a few eps from that corner, crosses the line on the side itself.
///
/// Mutant: a cut on the operand's own side given no record, red.
#[test]
fn a_split_where_a_side_lies_along_the_touch_records_the_end() {
    let slow = [
        (-1.0, -0.6),
        (1.0, -0.6),
        (1.0, 0.5),
        (0.934, 0.5),
        (0.9, 0.0),
        (0.784, 5.0 * flat()),
        (0.82, 0.5),
        (-1.0, 0.5),
    ];
    let body = united("a slow side", &slab(&slow, &[]), &rod(-1.2, 1.2));
    cut_in_two(
        "beside the corner",
        &body,
        (0.9 - 25.0 * tol().eps(), 0.0),
        (1.0, 0.0),
    );
}

/// **A cut's own rim past a touch leaves its end read**, however near the line's
/// reading stops to where the rim crosses the line: the rim is nowhere near the
/// touch itself.
///
/// Mutant: an edge taken to leave in doubt all of its window, red.
#[test]
fn a_split_whose_rim_crosses_the_line_short_of_the_plate_finishes() {
    let notch = [
        (-1.0, -0.6),
        (1.0, -0.6),
        (1.0, 0.5),
        (0.93, 0.5),
        (0.9, -0.12),
        (0.83, 0.0),
        (0.81, 0.5),
        (-1.0, 0.5),
    ];
    let body = united("a notch", &slab(&notch, &[]), &rod(-1.2, 1.2));
    let end = 0.9 + 0.03 * 0.12 / 0.62;
    for off in [40.0, 43.8, 60.0] {
        let what = format!("{off} eps short of the plate");
        cut_in_two(&what, &body, (end - off * tol().eps(), 0.0), (1.0, 3.0));
    }
}

/// **A rod that ends a few eps short of a hole's slanted side unites with the
/// plate**: between the two the touch is out of the rod's wall and still in the
/// plate's top, on a stretch too short to read, and the rod's rim keeps in band
/// of the side from the touch's end up to where the two meet.
///
/// Mutants, each red: a face read between the other's cuts; an edge's way to
/// its record read no further than the end.
#[test]
fn a_rod_that_ends_beside_a_slanted_side_unites() {
    let up = 300.0 * tol().eps();
    let rim = [(-1.0, -0.6), (1.0, -0.6), (1.0, 0.5), (-1.0, 0.5)];
    let hole = [
        (-0.8132, -0.168),
        (-0.64, -0.168),
        (-0.65, up),
        (-0.83 - 0.1 * up, up),
    ];
    let plate = slab(&rim, &[&hole]);
    for off in [5.0, 7.4] {
        let what = format!("{off} eps short of the side");
        united(&what, &plate, &rod(-1.2, -0.83 - off * tol().eps()));
    }
}

/// **A rod that ends beside a side nearly along its rim unites with the
/// plate**: the rim keeps in band of the side all the way to where the two
/// meet, and stands clear of it only at the far end of what is flat of the rim.
///
/// Mutant: an edge's longer way read at its middle alone, red.
#[test]
fn a_rod_that_ends_beside_a_side_nearly_along_its_rim_unites() {
    let (deep, slope) = (3.5 * flat(), 21.0 * tol().eps() / flat());
    let notch = [
        (-1.0, -0.6),
        (1.0, -0.6),
        (1.0, 0.5),
        (0.9 - slope * (0.5 + deep), 0.5),
        (0.9, -deep),
        (0.77, 0.26),
        (0.74, 0.5),
        (-1.0, 0.5),
    ];
    let plate = slab(&notch, &[]);
    for off in [2.9, -2.8] {
        let what = format!("{off} eps inside the side");
        united(
            &what,
            &plate,
            &rod(0.9 - slope * deep + off * tol().eps(), 1.2),
        );
    }
}

/// **A plane at a slant close to a rod's end finishes**, on a plain plate: what
/// is left of the touch on one side may be too short for its middle to stand
/// clear of its ends, and the records state both.
///
/// Mutant: a stretch left unread refused whatever the records state, red.
#[test]
fn a_split_a_few_eps_from_a_rods_end_finishes() {
    let rim = [(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    let plate = slab(&rim, &[]);
    for (lo, hi, side) in [(-0.6, 0.0, -1.0), (0.0, 0.7, 1.0)] {
        let body = united("plain", &plate, &rod(lo, hi));
        for off in [14.6, 19.2] {
            let what = format!("{off} eps inside {lo}..{hi}");
            let at = (side * off * tol().eps(), 0.0);
            cut_in_two(&what, &body, at, (0.05, 1.0));
        }
    }
}

/// The rim that crosses the line `y = z = 0` at `x`, and the rod's wall beside
/// it that holds the line.
fn rim_and_wall(body: &Body<f64>, x: f64) -> (EdgeKey, FaceKey) {
    let from = Point3::new(x, 0.0, 0.0);
    let passes = |e: EdgeKey| {
        let curve = body.stored_curve(e).unwrap();
        let (a, b) = curve.params();
        let at = |i| curve.carrier().eval(a + (b - a) * f64::from(i) / 4000.0);
        (0..=4000).any(|i| (at(i) - from).norm() < 1e-3)
    };
    let beside = |e| {
        let sides = topo::readback::edge_sides(body, e).unwrap().faces();
        let mut sides = [sides.0, sides.1].into_iter();
        sides.find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
    };
    let rims = body.edges().map(|(e, _)| e).filter(|&e| passes(e));
    rims.filter_map(|e| Some((e, beside(e)?))).next().unwrap()
}

/// The plate's top, `z = 0`.
fn top_of(body: &Body<f64>) -> FaceKey {
    face_of(
        body,
        |s| matches!(s, geom::Surface::Plane { frame } if frame.axis().z > 0.5 && frame.origin().z == 0.0),
    )
}

/// **An edge states no end across a notch in the other face.** A plate's side
/// crosses the line slowly, inside the wall's band all the way to a corner
/// that a record names. Along a whole rod the two are one meeting. Where the
/// rod is notched between them, the side meets nothing over the notch, and the
/// end is unrecorded.
///
/// Mutant: the edge read against the face's surface and not its trim, red.
#[test]
fn a_record_past_a_notch_states_no_end_before_it() {
    // Its far corner stands clear of the line at every eps the rows run at.
    let h = 0.5 * flat();
    let side = [(0.8, -0.8 * h), (-0.1, 0.1 * h)];
    let plate = [
        &[(-1.0, -0.5), (0.8, -0.5)],
        &side[..],
        &[(-0.1, 0.5), (-1.0, 0.5)],
    ]
    .concat();
    let plate = slab(&plate, &[]);
    let whole = rod(-0.6, 1.0);
    let foot = SketchPlane::xy_at(Point3::new(0.0, 0.0, -1.0));
    let tool = bulge_loop(corners(&[(0.3, -0.2), (0.5, -0.2), (0.5, 0.2), (0.3, 0.2)]));
    let tool = done(extruded(foot, vec![tool], 1.02, tol()));
    let BooleanResult::Body(notched) = topo::subtract(&whole, &tool, tol()).unwrap() else {
        panic!("a notch leaves the rod in one piece")
    };
    for (what, rod, ends) in [("whole", &whole, 0), ("notched", &notched.body, 1)] {
        let body = beside(&plate, rod);
        let top = top_of(&body);
        let at = |x: f64, y: f64| {
            let there = |p: Point3<f64>| p.x == x && p.y == y && p.z.abs() < 1e-9;
            body.vertex_points().find(|&(_, p)| there(p)).unwrap().0
        };
        let corner = at(0.8, -0.8 * h);
        // The wall that holds the line past the notch, and the rim it starts at.
        let (start, wall) = rim_and_wall(&body, -0.6);
        let kept = records(
            &body,
            [
                (Cell::Face(top), Cell::Face(wall)),
                (Cell::Edge(start), Cell::Face(top)),
                (Cell::Vertex(corner), Cell::Face(wall)),
            ],
        );
        assert_eq!(unrecorded_ends(&body, kept), Ok(ends), "{what}");
    }
}

/// **A record of an edge's end bounds the touch only where the edge stays on
/// the wall as far as that end.** A round-topped hole's arc rises through the
/// rod's line, over it, and comes down to a corner on the line. The touch
/// ends where the arc rises, and the corner's own record is of another
/// meeting of the same edge with the wall.
///
/// Mutant: every point of an edge taken as reached from the end, red.
#[test]
fn a_record_at_an_edges_far_end_bounds_no_touch_that_it_leaves() {
    let (r, from) = (0.15, 200.0_f64.to_radians());
    let at = |a: f64| (r * a.cos(), r * a.sin());
    let bulge = (from / 4.0).tan();
    let (start, end) = (at(from), at(0.0));
    let point = |(x, y)| Point2::new(x, y);
    // Counterclockwise the hole runs from the corner over to the start.
    let hole = bulge_loop(vec![
        (point(end), bulge),
        (point(start), 0.0),
        (point((start.0, -0.3)), 0.0),
        (point((end.0, -0.3)), 0.0),
    ]);
    let body = united("round-topped", &plate::<f64>(&[hole]), &rod(-0.6, 0.6));
    holds_its_end("round-topped", &body, |k| match k {
        // The rod's rims lie across the plate, circles too.
        ContactKind::EdgeFace(_, f) => {
            matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. }))
        }
        _ => false,
    });
}

/// **A closed rim reaches a record either way round it.** The rod is one full
/// turn, so its rim is one edge with one vertex, the seam's. A hole's tip
/// stands a hair off the line, in the rim's zero band, and its record is of
/// the rim. The rim starts between the two, so the short way from the line to
/// the tip runs through its start.
///
/// Mutant: a closed edge read one way round only, red.
#[test]
fn a_closed_rim_states_an_end_past_its_own_start() {
    let rim = [(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    let turned = |body: &Body<f64>, axis, angle| {
        let turn = Affine3::rotation_about_axis(Point3::origin(), axis, angle);
        topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap()
    };
    for tip in [-0.6, -0.2, 0.2, 0.6].map(|k| k * flat()) {
        let far = tip + 0.2_f64.copysign(tip);
        let plate = slab(&rim, &[&[(0.0, tip), (0.1, far), (-0.1, far)]]);
        // Its seam's plane passes half way between the line and the tip.
        let round = corners(&[(0.0, 0.0), (0.25, 0.0), (0.25, 0.6), (0.0, 0.6)]);
        let rod = revolved_about_y_at(round, Revolution::Full, tol());
        let rod = turned(&rod, Vec3::unit_z(), PI / 2.0);
        let rod = turned(&rod, Vec3::unit_x(), -PI / 2.0 + 0.5 * tip / 0.25);
        let up = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, 0.25)).unwrap();
        let rod = topo::transform_rigid(&rod, &up).unwrap();
        let body = beside(&plate, &rod);
        let top = Cell::Face(top_of(&body));
        let wall = face_of(&body, |s| matches!(s, geom::Surface::Cylinder { .. }));
        // Each rim is one closed edge, with the seam's vertex.
        let closed = |x: f64| {
            let at = |v| body.vertex_points().find(|&(w, _)| w == v).unwrap().1.x;
            let mut edges = body.edges().map(|(e, _)| e);
            let rim = edges.find(|&e| {
                let (from, to) = body.edge_vertices(e).unwrap();
                from == to && (at(from) - x).abs() < 1e-3
            });
            rim.unwrap()
        };
        let (near, far) = (closed(0.0), closed(-0.6));
        let there = |p: Point3<f64>| p.x == 0.0 && p.y == tip && p.z.abs() < 1e-9;
        let at_tip = body.vertex_points().find(|&(_, p)| there(p)).unwrap().0;
        let ends = [(top, Cell::Face(wall)), (Cell::Edge(far), top)];
        let one = records(&body, ends);
        assert_eq!(unrecorded_ends(&body, one), Ok(1), "tip {tip:e}: less it");
        let stated = (Cell::Vertex(at_tip), Cell::Edge(near));
        let both = records(&body, ends.into_iter().chain([stated]));
        assert_eq!(unrecorded_ends(&body, both), Ok(0), "tip {tip:e}");
    }
}

/// **An end where a circle starts is one end.** A ring lies on a plate,
/// touching it round a circle that a hole's corner stands on, at the place
/// the circle is measured from and away from it. The faces' record alone is
/// refused once.
///
/// Mutant: the two ends of the circle's own span kept apart, red.
#[test]
fn an_end_where_a_circle_starts_is_reported_once() {
    for turn in [0.0, 37.0_f64.to_radians()] {
        let at = |r: f64, a: f64| (r * (turn + a).cos(), r * (turn + a).sin());
        let hole = [at(0.6, 0.0), at(0.7, -0.15), at(0.8, 0.0), at(0.7, 0.15)];
        let rim = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let round = [(0.7, 0.1), (0.5, 0.1)].map(|(x, y)| (Point2::new(x, y), 1.0));
        let ring = revolved_about_y_at(round.to_vec(), Revolution::Full, tol());
        let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0);
        let up = geom_core::test_support::rigid(&up, tol());
        let ring = topo::transform_rigid(&ring, &up).unwrap();
        let body = beside(&slab(&rim, &[&hole]), &ring);
        let top = topo::test_support::face_facing(&body, 1.0);
        let ended = body
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Torus { .. })));
        let ends: Vec<_> = ended
            .map(|torus| {
                let faces = (Cell::Face(top), Cell::Face(torus));
                unrecorded_ends(&body, records(&body, [faces]))
            })
            .collect();
        assert!(ends.contains(&Ok(1)), "turned {turn}: {ends:?}");
        assert!(!ends.contains(&Ok(2)), "turned {turn}: {ends:?}");
    }
}

/// **No union or split of a plate and a rod is refused for an end of their
/// touch that it did not record.** The plate's corners and edges stand a hair
/// off the line the rod touches it along, from well inside the band's reach
/// of the line to well outside it, and the rod may stop flush with one. An
/// operation that decides nothing is free to refuse, as undecided.
#[test]
fn an_operation_records_every_end_of_a_rods_touch() {
    let mut r = test_utils::fuzz::start("an end of a rod's touch");
    let mut built = 0;
    for i in 0..test_utils::fuzz::scaled(3) {
        let near = |r: &mut test_utils::fuzz::Rng| {
            let side = [1.0, -1.0, 0.0][r.below(3)];
            side * flat() * r.log_uniform(3e-4, 30.0)
        };
        let (a, b) = (near(&mut r), near(&mut r));
        let (x, reach) = (r.range(-0.4, 0.0), r.range(0.05, 0.3));
        let rim = [(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
        let form = r.below(4);
        let (outline, holes, flush): (Vec<_>, Vec<Vec<_>>, _) = match form {
            0 => {
                let to = x + 0.1 + reach;
                let hole = vec![(x, a), (to, b), (to, 0.35), (x, 0.35)];
                (rim.to_vec(), vec![hole], to)
            }
            1 => {
                let hole = vec![(x, a), (x + reach, 0.2), (x, 0.3), (x - reach, 0.2)];
                (rim.to_vec(), vec![hole], x)
            }
            2 => {
                let (lo, hi) = ((x, -0.5), (x, 0.5));
                let tip = vec![(-1.0, -0.5), lo, (x + reach, a), hi, (-1.0, 0.5)];
                (tip, vec![], x + reach)
            }
            _ => {
                let to = x + reach;
                let step = vec![(x, -0.5), (x, a), (to, b), (0.6, 0.5), (-1.0, 0.5)];
                let step = core::iter::once((-1.0, -0.5)).chain(step).collect();
                (step, vec![], to)
            }
        };
        let (lo, hi) = [(-0.6, 0.6), (-1.2, flush), (flush, 1.2)][r.below(3)];
        let holes: Vec<&[(f64, f64)]> = holes.iter().map(Vec::as_slice).collect();
        let what = format!(
            "case {i}: {outline:?} less {holes:?}, rod {lo}..{hi}; {}",
            test_utils::fuzz::replay()
        );
        let owed = |why: String| {
            let end = why.contains("FaceFaceTangentEnd");
            assert!(!end, "{what}: {why}");
        };
        let body = match topo::union(&slab(&outline, &holes), &rod(lo, hi), tol()) {
            Ok(BooleanResult::Body(united)) => united.body.clone(),
            Ok(other) => panic!("{what}: {other:?}"),
            Err(why) => {
                owed(format!("{why:?}"));
                continue;
            }
        };
        built += 1;
        let at = Point3::new(r.range(-0.3, 0.1), 0.0, 0.0);
        let normal = Vec3::new(1.0, r.range(-0.3, 0.3), 0.0);
        let plane = topo::test_support::split_plane(at, normal, tol());
        if let Err(why) = topo::split(&body, &plane, tol()) {
            owed(format!("split at {at:?} across {normal:?}: {why:?}"));
        }
    }
    println!("{built} united");
}

/// **A touch with an end that no record states vouches for nothing it
/// holds.** The rod ends flush with the plate's sides, where its caps' rims
/// cross the plate's edges. With such a crossing's record gone, the census
/// names the crossing beside the end: the faces' record answers for a touch
/// only while every end of it is stated.
///
/// Mutant, red: the pair confirmed without its ends.
#[test]
fn a_touch_with_an_unstated_end_vouches_for_no_touch_in_it() {
    let body = united("flush", &plate::<f64>(&[]), &rod(-1.0, 1.0));
    let named = |records: &ContactRecords, a: EdgeKey, b: EdgeKey| {
        let found = body.validate_pseudomanifold(records, tol());
        found.err().unwrap_or_default().iter().any(|f| {
            let ValidationError::UnrecordedContact { contact, .. } = f else {
                return false;
            };
            matches!(*contact, CensusContact::EdgeEdgeCross { a: x, b: y, .. }
                if (x, y) == (a, b) || (x, y) == (b, a))
        })
    };
    let mut ends = 0;
    for row in body.records().rows() {
        if let ContactKind::EdgeEdge(a, b) = row.kind() {
            assert!(!named(body.records(), a, b), "recorded, and named");
            let kept = less(&body, |r| r == row.kind());
            assert!(named(&kept, a, b), "{a:?} on {b:?} is vouched for");
            ends += 1;
        }
    }
    assert_eq!(ends, 2, "a crossing at each end");
}
