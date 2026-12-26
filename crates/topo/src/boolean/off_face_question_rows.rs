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
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Band, Decide, Interval, Point3, Real as _, Tol, Vec3};

fn wall<T: Decide + AtRestPolicy>() -> (Body<T>, FaceKey) {
    let mut body = Body::<T>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
    (body, face)
}

fn band() -> Band {
    members::band(Tol::witness())
}

fn moved(draw: &mut Draw, at: f64) -> Off {
    draw.moved(at, Tol::witness())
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
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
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
    assert!(tally.open > 100, "{tally:?}");
}

/// The ladder over the clusters is asked alone, of runs that hold a chord's
/// two meetings with the wall: [`super::off_face`] finds them by a walk that
/// reads the same places first, and leaves its own escalation wherever one
/// of them refuses, so that no leaf certifies there whatever the ladder
/// says.
#[test]
fn an_edges_touches_off_a_face_record_what_every_member_records() {
    // A line square to the axis, `out` from it at azimuth `u`.
    fn line<T: Decide>(p: T, [u, z, out]: [Off; 3]) -> geom::Curve3<T> {
        let (u, z, out) = (off(p, u), off(p, z), off(p, out));
        let (s, c) = (u.sin(), u.cos());
        let touch = Point3::new(c * out, s * out, z);
        let along = Vec3::new(-s, c, T::zero()).normalize();
        let reach = T::from_f64(0.3);
        geom::Curve3::line(touch - along * reach, geom_core::UnitVec3::squared(along))
    }
    // The ladder's reading at one scalar, called at each.
    macro_rules! read {
        ($p:expr, $wall:expr, $pose:expr, $runs:expr, $t:ty) => {{
            let (body, face) = $wall;
            let surface = CylFrame::canonical(1.0).surface::<$t>(Tol::witness());
            let line = line::<$t>($p, $pose);
            let at = |(a, b): (f64, f64)| (<$t>::from_f64(a), <$t>::from_f64(b));
            let span = geom_brep::curve_pair::Span::new(&line, at((0.0, 0.6)));
            let rho = MedialDistance::Bounded(<$t>::one());
            let runs = ($runs.map(at).to_vec(), rho);
            super::every_cluster_off(body, (*face, &surface), &span, runs, band()).ok()
        }};
    }
    let (f, i) = (wall::<f64>(), wall::<Interval>());
    let mut draw = Draw(0x1050_6002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    // A chord's two crossings stand either side of its middle, about the
    // wall's trim, in the wall or off it.
    let (out, wide) = (0.98, 1e-3);
    let apart = f64::sqrt(1.0 - out * out);
    let run = |at: f64| (at - wide, at + wide);
    for _ in 0..1_500 {
        let u = draw.pick(&[0.0, 0.7, 1.5]) + draw.pick(&[-1.0, 0.0, 1.0]) * f64::acos(out);
        let z = draw.pick(&[-0.2, 0.0, 0.5, 0.5]);
        let pose = [u, z, out].map(|at| moved(&mut draw, at));
        let runs = [run(0.3 - apart), run(0.3 + apart)];
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| {
                let got = read!(p, &i, pose, runs, Interval);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read!(p, &f, pose, runs, f64),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("off_face: {said:?} {tally:?}");
    // A boundary member's gap in band reads "not clear" beside its
    // escalation, here at a member a rounding inside the band's edge.
    tally.holds_beside("off_face", 100);
}
