//! **A touch of two faces along a line or a circle is bounded by a record
//! at each of its ends** (`crates/topo/README.md` C3). Two bodies touch
//! along the curve, and the result gate ([`topo::finish`]) is handed the
//! records of the touch, all of them or all but one.
//!
//! Each row runs at `f64` and at `Interval`.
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

/// What the gate says of `body` handed `records`: `Ok` with how many ends
/// of the faces' touch it finds with no record, or every finding where one
/// is of anything but a missing record. An edge that lies along the touch
/// has bounds of its own, which want the same records and are not counted.
fn unrecorded_ends<T: Lane>(
    body: &Body<T>,
    records: ContactRecords,
) -> Result<usize, Vec<ValidationError>> {
    let Err(refused) = topo::finish(Built::of(body.clone()).recording(records), tol()) else {
        return Ok(0);
    };
    let mut ends = 0;
    for finding in refused.as_slice() {
        match finding {
            ValidationError::UnrecordedContact { contact, .. } => match contact {
                CensusContact::FaceFaceTangentEnd { .. } => ends += 1,
                CensusContact::EdgeFaceOverlap { .. } => {}
                _ => return Err(refused.as_slice().to_vec()),
            },
            _ => return Err(refused.as_slice().to_vec()),
        }
    }
    Ok(ends)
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
        let mut bounding = 0;
        for (i, lost) in rows.iter().enumerate().filter(|(_, r)| !of_faces(r)) {
            let kept = rows.iter().enumerate().filter(|&(j, _)| j != i);
            let kept: ContactRecords = kept.map(|(_, r)| r.clone()).collect();
            let found = unrecorded_ends(&body, kept);
            // The side along the line bounds nothing: it lies beside the
            // touch, between two of its ends.
            assert!(
                matches!(found, Ok(0 | 1)),
                "{what}, less {lost:?}: {found:?}"
            );
            bounding += found.unwrap();
        }
        assert_eq!(bounding, ends, "{what}: one record to an end");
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
