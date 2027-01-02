//! **A carrier that turns back from a plane** ([`super::walk`]'s turn): one
//! touch, wherever the turn stands, inside a piece, at a knot or beside
//! one, on a stretch between two knots, or at the span's own end.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};

use crate::curve_face::{CrossRefusal, Crossings, MeetingKind, OnSpan, cross};
use crate::curve_pair::{Span, SpanEnd};

/// The zeros every row is read at.
const ZEROS: [f64; 3] = [1e-6, 1e-9, 1e-12];

type Answer = Result<Crossings<f64>, CrossRefusal<f64>>;

fn band(zero: f64) -> Band {
    Band::new(zero, 10.0 * zero).unwrap()
}

/// The ground at height `h`.
fn ground(h: f64) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A quadratic over `[0, 1]` on `inner` knots, `x` near its parameter, its
/// control heights `z`.
fn carrier(inner: &[f64], z: &[f64]) -> Curve3<f64> {
    let knots = [&[0.0; 3][..], inner, &[1.0; 3][..]].concat();
    let last = z.len() as f64 - 1.0;
    let control = z.iter().enumerate();
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, 2).unwrap(),
        control
            .map(|(i, &z)| Point3::new(i as f64 / last, 0.0, z))
            .collect(),
        vec![1.0; z.len()],
    );
    Curve3::Nurbs(Arc::new(net.unwrap()))
}

/// The carriers that turn once: each with where it turns, and how low.
fn turning() -> Vec<(&'static str, Curve3<f64>, f64, f64)> {
    let least = |c: &Curve3<f64>| {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..200 {
            let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if c.eval(a).z < c.eval(b).z {
                hi = b;
            } else {
                lo = a;
            }
        }
        (lo + hi) / 2.0
    };
    // The two pieces of one knot meet at `(z₁ + z₂)/2`, with the slope
    // `2(z₂ − z₁)`.
    [
        ("inside a piece", carrier(&[], &[1.0, -1.0, 1.0])),
        (
            "inside a piece, unevenly",
            carrier(&[0.4], &[1.0, -0.2, 0.3, 2.0]),
        ),
        ("at a knot", carrier(&[0.5], &[1.0, 0.0, 0.0, 1.0])),
        (
            "a little past a knot",
            carrier(&[0.5], &[1.0, 1e-5, 0.0, 1.0]),
        ),
        (
            "a little before a knot",
            carrier(&[0.5], &[1.0, 0.0, 1e-5, 1.0]),
        ),
        (
            "rounding past a knot",
            carrier(&[0.5], &[1.0, 1e-15, 0.0, 1.0]),
        ),
        (
            "rounding before a knot",
            carrier(&[0.5], &[1.0, 0.0, 1e-15, 1.0]),
        ),
    ]
    .map(|(what, c)| {
        let at = least(&c);
        let low = c.eval(at).z;
        (what, c, at, low)
    })
    .into()
}

/// `answer` is one touch by `at`, its arc holding every parameter of `c`
/// within the band's escalation of height `h`, and no more than the band's
/// own reach past them.
fn assert_one_touch(what: &str, c: &Curve3<f64>, h: f64, at: f64, zero: f64, answer: &Answer) {
    let Ok(Crossings { meetings, .. }) = answer else {
        panic!("{what}: {answer:?}");
    };
    let [m] = meetings[..] else {
        panic!("{what}: one meeting: {answer:?}");
    };
    let MeetingKind::Touch { arc: (lo, hi) } = m.kind else {
        panic!("{what}: a touch: {answer:?}");
    };
    assert_eq!(m.on_span, OnSpan::Inside, "{what}");
    assert!(
        (c.eval(m.place.value()).z - h).abs() <= zero,
        "{what}: {m:?}"
    );
    let reach = 20.0 * zero.sqrt();
    assert!(
        at - reach < lo && hi < at + reach,
        "{what}: ({lo}, {hi}) by {at}"
    );
    for k in 0..=4000 {
        let t = at + reach * (f64::from(k) / 2000.0 - 1.0);
        let near = (c.eval(t).z - h).abs() < 9.99 * zero;
        assert!(
            !near || (lo <= t && t <= hi),
            "{what}: {t} outside ({lo}, {hi})"
        );
    }
}

/// **The turn is read against the band, wherever it stands**: on the
/// surface within the zero, one touch; in the gap, a window that holds it
/// and nothing found; past the band above, nothing; past it below, two
/// crossings either side, or a window over both where their reaches, at the
/// piece's greatest speed, do not part them.
///
/// Red where a turn at a knot is read by one piece alone, where the turn's
/// sign is read in the band, and where the arc is one piece's.
#[test]
fn a_turn_is_read_against_the_band_wherever_it_stands() {
    for zero in ZEROS {
        for (what, c, at, low) in turning() {
            for up in [0.0, 0.3, -0.3, 3.0, -3.0, 30.0, -30.0, 1e4, -1e4] {
                let h = low + up * zero;
                let answer = cross(&Span::new(&c, (0.0, 1.0)), &ground(h), band(zero));
                let what = format!("ε {zero:e}, {what}, {up} ε up");
                if up.abs() < 1.0 {
                    assert_one_touch(&what, &c, h, at, zero, &answer);
                    continue;
                }
                match &answer {
                    Err(refusal) => {
                        let held = |w: (f64, f64)| w.0 <= at + 1e-9 && at - 1e-9 <= w.1;
                        assert!(
                            up.abs() < 100.0
                                && refusal.found.is_empty()
                                && refusal.windows.iter().any(|w| held(w.window)),
                            "{what}: {answer:?}"
                        );
                    }
                    Ok(found) if up < 0.0 => {
                        assert!(
                            up < -10.0 && found.meetings.is_empty(),
                            "{what}: {answer:?}"
                        );
                    }
                    Ok(found) => {
                        let at_z: Vec<f64> =
                            found.meetings.iter().map(|m| m.place.value()).collect();
                        let crosses = |m: &crate::curve_face::Meeting<f64>| {
                            matches!(m.kind, MeetingKind::Cross)
                                && (c.eval(m.place.value()).z - h).abs() <= zero
                        };
                        assert!(
                            up > 10.0
                                && matches!(at_z[..], [a, b] if a < at && at < b)
                                && found.meetings.iter().all(crosses),
                            "{what}: {answer:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **A span that ends where the carrier turns touches at that end**, and
/// one that ends beside the turn, within the band of it, too: the half of
/// an edge split at its touch is read again against the same face. Beside a
/// knot the end's run crosses the knot, and a window holds it.
///
/// Red where a near end is read as a monotone piece's alone, which refuses
/// both halves, and where a touch by a knot is placed a sliver off it.
#[test]
fn each_half_of_a_carrier_split_at_its_touch_touches_at_the_split() {
    for zero in ZEROS {
        for (what, c, _, low) in turning() {
            let whole = cross(&Span::new(&c, (0.0, 1.0)), &ground(low), band(zero)).unwrap();
            let touch = whole.meetings[0].place.value();
            for beside in [0.0, 0.1, -0.1] {
                let cut = touch + beside * zero.sqrt();
                let halves = [((0.0, cut), SpanEnd::Stop), ((cut, 1.0), SpanEnd::Start)];
                for (span, end) in halves {
                    let answer = cross(&Span::new(&c, span), &ground(low), band(zero));
                    let what = format!("ε {zero:e}, {what}, cut at {beside}, {end:?}");
                    let found = match &answer {
                        Ok(found) => found,
                        Err(refusal) => {
                            let held = |w: (f64, f64)| w.0 <= cut && cut <= w.1;
                            assert!(
                                beside != 0.0
                                    && (cut - 0.5).abs() < zero.sqrt()
                                    && refusal.windows.iter().any(|w| held(w.window)),
                                "{what}: {answer:?}"
                            );
                            continue;
                        }
                    };
                    let [m] = found.meetings[..] else {
                        panic!("{what}: one meeting: {answer:?}");
                    };
                    assert_eq!(m.on_span.end(), Some(end), "{what}");
                    let (lo, hi) = match (m.kind, m.on_span) {
                        (MeetingKind::Touch { arc }, _) => arc,
                        // The end's own rounding past the turn is a crossing its run joins to it.
                        (MeetingKind::Cross, OnSpan::Joined { .. }) => continue,
                        _ => panic!("{what}: a touch: {answer:?}"),
                    };
                    assert!(
                        lo <= cut && cut <= hi && hi - lo > zero.sqrt() / 2.0,
                        "{what}: {m:?}"
                    );
                }
            }
        }
    }
}

/// **A span cut past its turn where the carrier is in the band's gap does
/// not touch at that end**: the turn reads on and the end does not, so which
/// of the two the meeting is stays open, over a window that holds both.
#[test]
fn an_end_in_the_gap_beside_a_turn_read_on_is_a_window() {
    for zero in ZEROS {
        // `z = (2t − 1)²`.
        let c = carrier(&[], &[1.0, -1.0, 1.0]);
        let off = (3.0 * zero).sqrt() / 2.0;
        for span in [(0.0, 0.5 + off), (0.5 - off, 1.0)] {
            let answer = cross(&Span::new(&c, span), &ground(0.0), band(zero));
            let Err(refusal) = &answer else {
                panic!("ε {zero:e}, {span:?}: {answer:?}");
            };
            let cut = if span.0 == 0.0 { span.1 } else { span.0 };
            let held = |t: f64, w: (f64, f64)| w.0 <= t && t <= w.1;
            assert!(
                refusal.found.is_empty()
                    && (refusal.windows.iter()).any(|w| held(cut, w.window) && held(0.5, w.window)),
                "ε {zero:e}, {span:?}: {answer:?}"
            );
        }
    }
}

/// **A stretch that lies on the plane between two knots is no one touch**:
/// the rail of four stations of degree two, level over its middle span. It
/// refuses, and the windows hold the level span; half the band off it as
/// on it; and past the band it crosses twice, or not at all.
///
/// Red where a level piece is read as turning.
#[test]
fn a_level_span_between_two_knots_is_refused_and_not_one_touch() {
    let (lo, hi) = (1.0 / 3.0, 2.0 / 3.0);
    let c = carrier(&[lo, hi], &[1.0, 0.0, 0.0, 0.0, 1.0]);
    assert!(
        c.eval(lo).z.abs() < 1e-15 && c.eval(0.5).z.abs() < 1e-15 && c.eval(hi).z.abs() < 1e-15
    );
    for zero in ZEROS {
        for up in [0.0, 0.5, -0.5, 3.0, -3.0] {
            let answer = cross(&Span::new(&c, (0.0, 1.0)), &ground(up * zero), band(zero));
            let Err(refusal) = &answer else {
                panic!("ε {zero:e}, {up} ε up: {answer:?}");
            };
            for k in 0..=100 {
                let t = lo + (hi - lo) * f64::from(k) / 100.0;
                let held = |w: (f64, f64)| w.0 <= t && t <= w.1;
                assert!(
                    refusal.windows.iter().any(|w| held(w.window)),
                    "ε {zero:e}, {up} ε up, {t}: {answer:?}"
                );
            }
        }
        for (up, count) in [(30.0, 2), (-30.0, 0)] {
            let answer = cross(&Span::new(&c, (0.0, 1.0)), &ground(up * zero), band(zero));
            assert!(
                matches!(&answer, Ok(found) if found.meetings.len() == count),
                "ε {zero:e}, {up} ε up: {answer:?}"
            );
        }
    }
}

/// **A span whose end is on the plane and whose turn beside it is in the
/// band's gap past it does not touch at that end**: whether it dips through is
/// undecided, over a window that holds both.
///
/// Red where a turn in the gap is taken as on the surface.
#[test]
fn an_end_on_the_plane_beside_a_turn_in_the_gap_is_a_window() {
    for zero in ZEROS {
        // `z = (2t − 1)²`, and the plane three zeros over its least.
        let c = carrier(&[], &[1.0, -1.0, 1.0]);
        let off = (3.0 * zero).sqrt() / 2.0;
        for (span, cut) in [((0.5 - off, 1.0), 0.5 - off), ((0.0, 0.5 + off), 0.5 + off)] {
            let answer = cross(&Span::new(&c, span), &ground(3.0 * zero), band(zero));
            let Err(refusal) = &answer else {
                panic!("ε {zero:e}, {span:?}: {answer:?}");
            };
            let held = |t: f64, w: (f64, f64)| w.0 <= t && t <= w.1;
            assert!(
                refusal.found.is_empty()
                    && (refusal.windows.iter()).any(|w| held(cut, w.window) && held(0.5, w.window)),
                "ε {zero:e}, {span:?}: {answer:?}"
            );
        }
    }
}

/// **A turn on the plane beside a knot that is in the band's gap over it is
/// one touch, at the turn**, on whichever side of the knot it stands.
///
/// Red where one piece at the knot alone is read for a turn.
#[test]
fn a_turn_on_the_plane_beside_a_knot_in_the_gap_is_one_touch() {
    for zero in ZEROS {
        // From the knot, at height nought, the piece that turns is
        // `u² − 2du(1 − u)`, least at `d/(1 + 2d)`: there `d²/(1 + 2d)` below.
        let d = (3.0 * zero).sqrt();
        let (at, low) = (d / (1.0 + 2.0 * d), -d.powi(2) / (1.0 + 2.0 * d));
        for (what, c, at) in [
            ("after", carrier(&[0.5], &[1.0, d, -d, 1.0]), 0.5 + at / 2.0),
            (
                "before",
                carrier(&[0.5], &[1.0, -d, d, 1.0]),
                0.5 - at / 2.0,
            ),
        ] {
            let what = format!("ε {zero:e}, {what} the knot");
            assert!((c.eval(at).z - low).abs() < 1e-15, "{what}");
            let answer = cross(&Span::new(&c, (0.0, 1.0)), &ground(low), band(zero));
            assert_one_touch(&what, &c, low, at, zero, &answer);
        }
    }
}

/// **A span cut past its turn where the form reads the end near and the
/// end's own point is off keeps its touch open**: the carrier touches a
/// cylinder of radius one and runs out to ten, so the form's distance, over
/// its greatest rate on the whole net, is under a fifth of the end's. The end
/// is no meeting, and the touch beside it stays in a window.
///
/// Red where the end is proposed without its own point read: it is dropped as
/// off, and the touch with it.
#[test]
fn a_touch_beside_an_end_that_only_the_form_reads_near_is_not_lost() {
    for zero in ZEROS {
        let round = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        // `z = 1 + 9(2t − 1)²`, twenty zeros off at the cut.
        let c = carrier(&[], &[10.0, -8.0, 10.0]);
        let off = (20.0 * zero / 9.0).sqrt() / 2.0;
        for span in [(0.0, 0.5 + off), (0.5 - off, 1.0)] {
            let answer = cross(&Span::new(&c, span), &round, band(zero));
            let Err(refusal) = &answer else {
                panic!("ε {zero:e}, {span:?}: {answer:?}");
            };
            assert!(
                refusal.found.is_empty()
                    && (refusal.windows.iter()).any(|w| w.window.0 <= 0.5 && 0.5 <= w.window.1),
                "ε {zero:e}, {span:?}: {answer:?}"
            );
        }
    }
}
