//! **Whether a face may hold an unplaced stretch of an edge, a box against
//! its members** ([`super::first_held`] over [`super::window_off_face`]): on
//! a quarter wall, about its trim, one to three stretches of three widths of a
//! chord, a near touch and a touch. And whether a window is off the face
//! ([`super::window_off_face`]), past the wall's trim.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{BooleanError, FaceKey, first_held, window_off_face};
use crate::Body;
use crate::boolean::{BooleanDecision, Coincide, DeclarationRead};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Real as _, Tol, Vec3};

/// **A window the face holds answers past one in band**, which refuses
/// where the face holds none; a refusal of the whole query stops there.
#[test]
fn a_window_the_face_holds_answers_past_one_in_band() {
    let band = members::band(Tol::witness());
    let in_band = || {
        BooleanError::escalated_on(
            BooleanDecision::Coincidence(Coincide::EdgeOnPlane, DeclarationRead::Moot),
            geom_core::Indeterminate {
                margin: geom_core::MarginDiag::value(f64::midpoint(band.zero(), band.escalate())),
                band,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                terminal_sliver: false,
            },
        )
    };
    let read = |w: &usize| match w {
        0 => Err(in_band()),
        1 => Ok(false),
        2 | 3 => Ok(true),
        _ => Err(BooleanError::ClassificationInvariant { what: "a fault" }),
    };
    let got = first_held([0, 1, 2, 3], read);
    assert!(matches!(got, Ok(Some(2))), "{got:?}");
    let got = first_held([1, 0, 1], read);
    assert!(matches!(got, Err(BooleanError::Escalated(..))), "{got:?}");
    let got = first_held([1, 1], read);
    assert!(matches!(got, Ok(None)), "{got:?}");
    let got = first_held([0, 4, 2], read);
    assert!(
        matches!(got, Err(BooleanError::ClassificationInvariant { .. })),
        "{got:?}"
    );
}

fn wall<T: Decide + AtRestPolicy>() -> (Body<T>, FaceKey) {
    let mut body = Body::<T>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
    (body, face)
}

/// A line square to the axis, `out` from it at azimuth `u`.
fn line<T: Decide>(p: T, [u, z, out]: [Off; 3]) -> geom::Curve3<T> {
    let (u, z, out) = (off(p, u), off(p, z), off(p, out));
    let (s, c) = (u.sin(), u.cos());
    let touch = Point3::new(c * out, s * out, z);
    let along = Vec3::new(-s, c, T::zero()).normalize();
    let reach = T::from_f64(0.3);
    geom::Curve3::line(touch - along * reach, geom_core::UnitVec3::along(along))
}

#[test]
fn a_held_window_records_what_every_member_records() {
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
    let mut draw = Draw(0x1105_2005);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..600 {
        // A chord's two crossings stand either side of its middle, about the
        // wall's trim, in the wall or off it.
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
    eprintln!("windows: {said:?} {tally:?}");
    // A boundary member's gap in band reads "not clear" beside its
    // escalation, at a member a rounding inside the band's edge.
    tally.holds_beside("first_held", 150);
}

/// Whether the window `(a, b)` of the [`line`] at `pose` is off the wall, whose
/// trim runs over azimuth `[0, 1.5]`.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls window_off_face, which
// carries the bound; the row reads no bracket
fn off_the_wall<T: Decide + AtRestPolicy + geom_core::Bounds>(
    (body, face): &(Body<T>, FaceKey),
    p: T,
    pose: [Off; 3],
    (a, b): (f64, f64),
) -> Option<bool> {
    let tol = Tol::witness();
    let surface = CylFrame::canonical(1.0).surface::<T>(tol);
    let line = line::<T>(p, pose);
    let span = geom_brep::curve_pair::Span::new(&line, (T::from_f64(0.0), T::from_f64(0.6)));
    let window = (T::from_f64(a), T::from_f64(b));
    window_off_face(body, *face, &surface, &span, window, members::band(tol)).ok()
}

/// The wall, its sense set so that it holds the patch its trim bounds.
fn patch<T: Decide + AtRestPolicy>() -> (Body<T>, FaceKey) {
    let (mut body, face) = wall::<T>();
    set_sheet_sense(&mut body, face, geom_brep::FaceSense::ALONG, Tol::witness());
    (body, face)
}

/// **A window that a box shows off the face is off it at every member, and
/// neither leaves anything of the walk that showed it.** Chords, near touches
/// and touches, past the wall's trim. Red where the walk's readings stay beside
/// the answer, which leaves boxes open, and where only its undecided ones go,
/// which parts boxes from members: a piece reads in band at one member and is
/// decided at another.
#[test]
fn a_window_off_the_face_leaves_nothing_at_any_member() {
    let tol = Tol::witness();
    let (f, i) = (patch::<f64>(), patch::<Interval>());
    let mut draw = Draw(0x2712_2026);
    let mut tally = Tally::default();
    for _ in 0..600 {
        let out = draw.pick(&[0.98, 0.9999, 1.0, 1.0, 1.0, 1.0 + 1e-4]);
        let pose = [draw.pick(&[-0.8, 2.3, 3.6]), draw.pick(&[0.0, 0.5]), out];
        let pose = pose.map(|at| draw.moved(at, tol));
        let wide = draw.pick(&[1e-6, 1e-3, 3e-2, 0.25]);
        let window = (0.3 - wide, 0.3 + wide);
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| off_the_wall(&i, p, pose, window).filter(|&off| off),
            |p| off_the_wall(&f, p, pose, window),
            || format!("{pose:?} {window:?} ±{half:e}"),
        );
    }
    tally.holds("window_off_face", 580);
}

/// **A window of which one half alone is off the face keeps the readings of
/// both.** A chord that enters the wall within its trim and leaves it past it:
/// its second half alone is off the face, and leaves nothing.
#[test]
fn a_window_off_the_face_by_one_half_keeps_what_both_read() {
    let wall = patch::<f64>();
    let pose = [1.7, 0.5, 0.98].map(|at| (at, 0.0, 0.0));
    let read = |window| {
        let frame = Bracket::open();
        let off = off_the_wall(&wall, 0.0, pose, window);
        (off, frame.finish().verdicts.len())
    };
    let (whole, second) = (read((0.05, 0.55)), read((0.3, 0.55)));
    let first = read((0.05, 0.3));
    assert_eq!(second, (Some(true), 0), "the half past the trim");
    assert_eq!((whole.0, first.0), (Some(false), Some(false)), "held");
    assert!(whole.1 > first.1, "{whole:?} beside {first:?}");
}

/// A coaxial circle's arc `out` from the axis (a touch all along it), or a
/// ruling `out` from it: an edge that runs along its touch of the wall.
fn along<T: Decide>(ruling: bool, p: T, [u, z, out]: [Off; 3]) -> geom::Curve3<T> {
    let (u, z, out) = (off(p, u), off(p, z), off(p, out));
    let (s, c) = (u.sin(), u.cos());
    if ruling {
        let from = Point3::new(c * out, s * out, z - T::from_f64(0.3));
        return geom::Curve3::line(from, geom_core::UnitVec3::along(Vec3::unit_z()));
    }
    geom::Curve3::circle(
        Point3::new(T::zero(), T::zero(), z),
        Vec3::unit_z(),
        geom_core::Size::fixture(out),
        Vec3::new(c, s, T::zero()),
    )
}

/// [`off_the_wall`] of any `curve`.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls window_off_face, which
// carries the bound; the row reads no bracket
fn off_by<T: Decide + AtRestPolicy + geom_core::Bounds>(
    (body, face): &(Body<T>, FaceKey),
    curve: &geom::Curve3<T>,
    (a, b): (f64, f64),
) -> Option<bool> {
    let tol = Tol::witness();
    let surface = CylFrame::canonical(1.0).surface::<T>(tol);
    let span = geom_brep::curve_pair::Span::new(curve, (T::from_f64(0.0), T::from_f64(0.6)));
    let window = (T::from_f64(a), T::from_f64(b));
    window_off_face(body, *face, &surface, &span, window, members::band(tol)).ok()
}

/// **A box and its members on windows beside the wall's trim, whatever the
/// answer**: chords, near touches, touches, and edges that run along the touch.
/// No answer is another's at a member. How many boxes part from a member with
/// nothing open is printed by the answer.
#[test]
fn review_11907_windows_about_the_trim() {
    let tol = Tol::witness();
    let (f, i) = (patch::<f64>(), patch::<Interval>());
    let seed = std::env::var("REVIEW_SEED").map_or(11907, |s| s.parse().unwrap());
    for kind in 0..3 {
        for held in [false, true] {
            let mut draw = Draw(seed + kind);
            let mut tally = Tally::default();
            for _ in 0..500 {
                let out = draw.pick(&[0.98, 0.9999, 1.0, 1.0, 1.0, 1.0 + 1e-4]);
                let at = draw.pick(&[-0.8, -0.03, -1e-3, 0.0, 0.7, 1.5, 1.5 + 1e-3, 1.53, 2.3]);
                let pose = [at, draw.pick(&[-0.3, 0.0, 0.5, 1.0, 1.31]), out];
                let pose = pose.map(|at| draw.moved(at, tol));
                let wide = draw.pick(&[1e-6, 1e-3, 3e-2, 0.25]);
                let window = (0.3 - wide, 0.3 + wide);
                let half = draw.half(tol);
                macro_rules! read {
                    ($wall:expr, $p:expr) => {{
                        let curve = match kind {
                            0 => line($p, pose),
                            _ => along(kind == 1, $p, pose),
                        };
                        off_by(&$wall, &curve, window)
                    }};
                }
                trial(
                    &mut tally,
                    (half, tol),
                    |p| read!(i, p).filter(|&off| off != held),
                    |p| read!(f, p),
                    || format!("{kind} {pose:?} {window:?} ±{half:e}"),
                );
            }
            let shown: Vec<_> = tally
                .shown
                .iter()
                .map(|s| s.chars().take(700).collect::<String>())
                .collect();
            tally.shown = Vec::new();
            eprintln!("REVIEW window kind {kind} held {held}: {tally:?} {shown:#?}");
            if !held {
                tally.answers_alike("off", 1);
            }
        }
    }
}
