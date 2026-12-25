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
use geom_core::{Band, Decide, Interval, Point3, Real as _, Tol, Vec3};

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
    (
        at,
        draw.near(Tol::witness()),
        draw.pick(&[0.0, 0.0, 1.0, -1.0]),
    )
}

#[test]
fn a_ball_clear_of_a_boundary_records_what_every_member_records() {
    fn ball<T: Decide>(p: T, pose: [Off; 3]) -> (Point3<T>, T, MedialDistance<T>) {
        let [u, z, radius] = pose.map(|c| off(p, c));
        let foot = Point3::new(u.cos(), u.sin(), z);
        (foot, radius, MedialDistance::Bounded(T::one()))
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
                let (foot, radius, rho) = ball(p, pose);
                let got = ball_clear_of_boundary(&i.0, i.1, foot, radius, rho, band()).ok();
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| {
                let (foot, radius, rho) = ball(p, pose);
                ball_clear_of_boundary(&f.0, f.1, foot, radius, rho, band()).ok()
            },
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("ball: {said:?} {tally:?}");
    tally.holds("ball_clear_at", 500);
}

#[test]
fn an_edges_touches_off_a_face_record_what_every_member_records() {
    // A line square to the axis, touching the wall about azimuth `u`.
    fn line<T: Decide>(p: T, [u, z, out]: [Off; 3]) -> geom::Curve3<T> {
        let (u, z, out) = (off(p, u), off(p, z), off(p, out));
        let (s, c) = (u.sin(), u.cos());
        let touch = Point3::new(c * out, s * out, z);
        let along = Vec3::new(-s, c, T::zero()).normalize();
        let reach = T::from_f64(0.3);
        geom::Curve3::line(touch - along * reach, geom_core::UnitVec3::squared(along))
    }
    let (f, i) = (wall::<f64>(), wall::<Interval>());
    let frame = CylFrame::canonical(1.0);
    let walls = (
        frame.surface::<f64>(Tol::witness()),
        frame.surface::<Interval>(Tol::witness()),
    );
    let mut draw = Draw(0x1050_6002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..400 * std::env::var("MULT").ok().and_then(|m| m.parse::<usize>().ok()).unwrap_or(1) {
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
        let half = (if std::env::var("WIDE").is_ok() { draw.pick(&[1e2, 1e4, 1e5, 1e6]) } else { draw.pick(&[0.1, 0.6, 3.0, 10.0, 1e3]) }) * Tol::witness().eps();
        trial(
            &mut tally,
            half,
            |p| {
                let (line, span) = (line(p, pose), (Interval::zero(), Interval::from_f64(0.6)));
                let whole = geom_brep::curve_pair::Span::new(&line, span);
                let got = super::off_face(&i.0, i.1, &walls.1, &whole, span, band()).ok();
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| {
                let (line, span) = (line(p, pose), (0.0, 0.6));
                let whole = geom_brep::curve_pair::Span::new(&line, span);
                super::off_face(&f.0, f.1, &walls.0, &whole, span, band()).ok()
            },
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("off_face: {said:?} {tally:?}");
    tally.holds("off_face", 30);
}
