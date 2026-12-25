//! **Whether a face may hold an unplaced stretch, over wider draws than
//! `window_question_rows`' own** ([`super::first_held`]): one to three
//! stretches of three widths, of a chord, a near touch and a touch. A "yes"
//! is a stretch not certified off the face, which a member may certify, so
//! the claim is that no box says it alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{FaceKey, first_held, window_off_face};
use crate::Body;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Real as _, Tol, Vec3};

fn wall<T: Decide + AtRestPolicy>() -> (Body<T>, FaceKey) {
    let mut body = Body::<T>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
    (body, face)
}

fn line<T: Decide>(p: T, [u, z, out]: [Off; 3]) -> geom::Curve3<T> {
    let (u, z, out) = (off(p, u), off(p, z), off(p, out));
    let (s, c) = (u.sin(), u.cos());
    let touch = Point3::new(c * out, s * out, z);
    let along = Vec3::new(-s, c, T::zero()).normalize();
    let reach = T::from_f64(0.3);
    geom::Curve3::line(touch - along * reach, geom_core::UnitVec3::squared(along))
}

fn drive(seed: u64, boxes: usize) {
    macro_rules! read {
        ($p:expr, $wall:expr, $pose:expr, $windows:expr, $t:ty) => {{
            let (body, face) = $wall;
            let surface = CylFrame::canonical(1.0).surface::<$t>(Tol::witness());
            let line = line::<$t>($p, $pose);
            let at = |(a, b): (f64, f64)| (<$t>::from_f64(a), <$t>::from_f64(b));
            let span = geom_brep::curve_pair::Span::new(&line, at((0.0, 0.6)));
            let band = members::band(Tol::witness());
            first_held($windows.iter().copied().map(at), |w| {
                window_off_face(body, *face, &surface, &span, *w, band).map(|off| !off)
            })
            .ok()
            .map(|first| first.is_some())
        }};
    }
    let tol = Tol::witness();
    let (f, i) = (wall::<f64>(), wall::<Interval>());
    let mut draw = Draw(seed);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..boxes {
        let out = draw.pick(&[0.98, 0.98, 0.9999, 1.0, 1.0 + 1e-4]);
        let turn = if out < 1.0 { f64::acos(out) } else { 0.0 };
        let apart = f64::sin(turn);
        let u = draw.pick(&[0.0, 0.7, 1.5]) + draw.pick(&[-1.0, 0.0, 1.0]) * turn;
        let z = draw.pick(&[-0.2, 0.0, 0.5, 1.0]);
        let pose = [u, z, out].map(|at| draw.moved(at, tol));
        let windows: Vec<(f64, f64)> = (0..draw.pick(&[1usize, 2, 3]))
            .map(|_| {
                let at = 0.3 + draw.pick(&[-1.0, 0.0, 1.0]) * apart;
                let wide = draw.pick(&[1e-6, 1e-3, 3e-2]);
                (at - wide, at + wide)
            })
            .collect();
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read!(p, &i, pose, windows, Interval);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read!(p, &f, pose, windows, f64),
            || format!("{pose:?} {windows:?} ±{half:e}"),
        );
    }
    eprintln!("wider windows: {said:?} {tally:?}");
    tally.holds_beside("first_held", boxes / 10);
}

#[test]
fn a_held_window_of_a_wider_draw_is_every_members() {
    drive(0x1125_0003, 1_200);
}
#[test]
fn a_held_window_of_a_wider_draw_is_every_members_again() {
    drive(0x1125_0004, 1_200);
}
#[test]
fn a_held_window_of_a_wider_draw_is_every_members_a_third_time() {
    drive(0x1125_0005, 1_200);
}
