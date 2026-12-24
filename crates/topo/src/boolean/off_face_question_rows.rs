//! **A ball clear of a face's boundary, and an edge's touches off a face, a
//! box against its members** ([`super::super::face_reading`]'s
//! `ball_clear_of_boundary`, [`super::off_face`]): on a quarter wall, about
//! its trim.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::Body;
use crate::boolean::face_reading::ball_clear_of_boundary;
use crate::entity::FaceKey;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
use geom_brep::curve_face::carrier_distance::MedialDistance;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Bounds, Decide, Interval, Point3, Tol, Vec3};

fn wall<T: Decide + AtRestPolicy>() -> (Body<T>, FaceKey) {
    let mut body = Body::<T>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
    (body, face)
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `at + c + k p`.
type Off = (f64, f64, f64);

fn off<T: Decide>(p: T, (at, c, k): Off) -> T {
    T::from_f64(at) + T::from_f64(c) + T::from_f64(k) * p
}

fn moved(draw: &mut Draw, at: f64) -> Off {
    (at, draw.near(), draw.pick(&[0.0, 0.0, 1.0, -1.0]))
}

#[test]
fn a_ball_clear_of_a_boundary_records_what_every_member_records() {
    fn read<T: Decide + Bounds>(
        p: T,
        (body, face): &(Body<T>, FaceKey),
        pose: [Off; 3],
    ) -> Option<bool> {
        let [u, z, radius] = pose.map(|c| off(p, c));
        let foot = Point3::new(u.cos(), u.sin(), z);
        let rho = MedialDistance::Bounded(T::one());
        ball_clear_of_boundary(body, *face, foot, radius, rho, band()).ok()
    }
    let (f, i) = (wall::<f64>(), wall::<Interval>());
    let mut draw = Draw(0x1050_6001);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..3_000 {
        let z = draw.pick(&[0.25, 0.5]);
        let pose = [
            moved(&mut draw, 0.7),
            moved(&mut draw, z),
            moved(&mut draw, z),
        ];
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| {
                let got = read(p, &i, pose);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, &f, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("ball: {said:?} {tally:?}");
    tally.holds("ball_clear_at", 500);
}

#[test]
fn an_edges_touches_off_a_face_record_what_every_member_records() {
    fn read<T: geom_brep::ScalarLanes + Bounds>(
        p: T,
        (body, face): &(Body<T>, FaceKey),
        [u, z, out]: [Off; 3],
    ) -> Option<bool> {
        let surface = CylFrame::canonical(1.0).surface::<T>(Tol::witness());
        let (u, z, out) = (off(p, u), off(p, z), off(p, out));
        let (s, c) = (u.sin(), u.cos());
        // A line square to the axis, touching the wall about azimuth `u`.
        let touch = Point3::new(c * out, s * out, z);
        let along = Vec3::new(-s, c, T::zero()).normalize();
        let reach = T::from_f64(0.3);
        let line = geom::Curve3::line(touch - along * reach, geom_core::UnitVec3::squared(along));
        let span = (T::zero(), T::from_f64(0.6));
        let whole = geom_brep::curve_pair::Span::new(&line, span);
        super::off_face(body, *face, &surface, &whole, span, band()).ok()
    }
    let (f, i) = (wall::<f64>(), wall::<Interval>());
    let mut draw = Draw(0x1050_6002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..400 {
        // A touch, or a chord whose two crossings stand either side of the
        // touch: one of them about the trim, the other in the face or off it.
        let out = draw.pick(&[1.0, 0.98]);
        let apart = f64::acos(out);
        let u = draw.pick(&[0.0, 0.7, 1.5]) + draw.pick(&[-1.0, 1.0]) * apart;
        let z = draw.pick(&[-0.2, 0.0, 0.5, 0.5]);
        let pose = [
            moved(&mut draw, u),
            moved(&mut draw, z),
            moved(&mut draw, out),
        ];
        let half = draw.pick(&[0.1, 0.6, 3.0, 10.0, 1e3]) * Tol::witness().eps();
        trial(
            &mut tally,
            half,
            |p| {
                let got = read(p, &i, pose);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, &f, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("off_face: {said:?} {tally:?}");
    tally.holds("off_face", 30);
}
