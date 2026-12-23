//! Review probes: each crossing of a curve that passes a surface twice, read
//! alone, over boxes and at their members (review of PR 10148). Ignored: they
//! print, and pin nothing. Each line of a sweep is one pose, so two trees'
//! outputs diff. Run one with
//! `cargo test -p topo --lib review_trim_sweeps -- --ignored --nocapture`.
//!
//! - `one crossing`: 1080 poses of a line whose tilt is boxed. `ESC` is an
//!   answer over an undecided question, `PARTED` one whose record differs
//!   from the `f64` centre's with nothing undecided.
//! - `two crossings`: 4668 box readings of a circle over a plane. A cell is
//!   the side read and how many questions it left undecided; a side that a
//!   member read at `f64` does not share is `UNSOUND`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::print_stdout,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use super::{FaceCrossings, FaceMeeting, face_crossings};
use crate::body::Body;
use crate::boolean::{Operand, reduce::Placed};
use crate::contain::FaceContainment;
use crate::entity::FaceKey;
use geom::Curve3;
use geom_brep::curve_pair::Span;
use geom_core::k_stats::{Bracket, Verdict};
use geom_core::{Band, Bounds, Interval, Point3, Real, Tol, Vec3};
use std::fmt::Write as _;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

#[derive(Clone, Debug)]
struct Read {
    side: String,
    undecided: Vec<&'static str>,
    verdicts: Vec<Verdict>,
}

fn read_nth<T>(
    (y, face): (&Body<T>, FaceKey),
    carrier: &Curve3<T>,
    run: (T, T),
    nth: usize,
) -> Option<Read>
where
    T: geom_core::Certifies
        + Bounds
        + geom_brep::curve_face::StoresCrossing
        + crate::props::AtRestPolicy,
{
    let surface = y.proven_face(face).expect_described().clone();
    let span = Span::new(carrier, run);
    let zero = band().zero();
    let narrow = Band::new(zero, 1.25 * zero).unwrap();
    let mut answer = match geom_brep::curve_face::cross(&span, &surface, narrow) {
        Ok(a) => a,
        Err(_) => return None,
    };
    if nth >= answer.meetings.len() {
        return None;
    }
    let m = answer.meetings.remove(nth);
    answer.meetings.clear();
    answer.meetings.push(m);
    let b = Bracket::open();
    let got = face_crossings(
        (y, Operand::B),
        face,
        &surface,
        &span,
        Ok(answer),
        &|place| place.stored(&span, &surface, band()),
        band(),
    );
    let rec = b.finish();
    let side = match got {
        Ok(FaceCrossings::Met { meetings, .. }) => match &meetings[..] {
            [FaceMeeting::Inside { placed, .. }] => match placed {
                Placed::At(FaceContainment::OnEdge(_), _) => "edge".into(),
                Placed::At(FaceContainment::OnVertex(_), _) => "vertex".into(),
                Placed::At(FaceContainment::In, _) => "in".into(),
                Placed::Out => "out".into(),
                _ => "?".into(),
            },
            _ => format!("{}m", meetings.len()),
        },
        Ok(FaceCrossings::Refused(_)) => "refused".into(),
        Ok(FaceCrossings::BesideTrim(_)) => "beside".into(),
        Ok(_) => "other".into(),
        Err(e) => format!("ERR {e:?}").chars().take(60).collect(),
    };
    Some(Read {
        side,
        undecided: rec
            .escalations
            .iter()
            .map(|e| e.source.predicate.unwrap_or("-"))
            .collect(),
        verdicts: rec.verdicts,
    })
}

fn definite(s: &str) -> bool {
    ["in", "out", "edge", "vertex"].contains(&s)
}

/// The circle of radius 1 standing `h` over `y = 0`, moved by `dx`.
fn circle<T: Real + geom_core::Decide>(h: T, dx: T) -> Curve3<T> {
    Curve3::Circle(geom::Circle::new(
        geom::Frame::new(
            Point3::new(dx, h - T::one(), T::zero()),
            -Vec3::unit_z(),
            Vec3::new(T::zero(), -T::one(), T::zero()),
        ),
        geom_core::Size::fixture(T::one()),
    ))
}

fn low_y(y: &Body<f64>) -> FaceKey {
    y.faces()
        .map(|(k, _)| k)
        .find(|&k| {
            crate::face_normal::face_plane(y, k)
                .is_some_and(|p| p.normal.dot(Vec3::unit_y()) < -0.5)
        })
        .unwrap()
}

#[test]
#[ignore = "a review sweep: prints, and pins nothing"]
fn review_sweep_two_crossings() {
    let zero = band().zero();
    let mut out = String::new();
    let (mut n, mut unsound, mut parted, mut certified, mut esc_answer) = (0, 0, 0, 0, 0);
    let turn = std::f64::consts::PI;
    let offs: [Option<f64>; 7] = [
        None,
        Some(-15.0),
        Some(-5.0),
        Some(0.0),
        Some(5.0),
        Some(15.0),
        Some(40.0),
    ];
    let mut parted_by = std::collections::BTreeMap::<String, usize>::new();
    for h in [5.0, 9.0, 11.0, 14.0, 21.0, 40.0, 1e3, 1e6] {
        let hh = h * zero;
        let c = (hh * (2.0 - hh)).sqrt();
        for a in offs {
            for b in offs {
                // Trim edge past the first crossing by `a` zero bands of height, and past the second by `b`.
                let lo = a.map_or(-1.0, |a: f64| -c - a * zero / c);
                let hi = b.map_or(1.0, |b: f64| c + b * zero / c);
                if hi - lo < 1e-5 {
                    continue;
                }
                let yf: Body<f64> =
                    crate::test_support::brick((lo, hi), (0.0, 1.0), (-1.0, 1.0), Tol::witness());
                let yi: Body<Interval> =
                    crate::test_support::brick((lo, hi), (0.0, 1.0), (-1.0, 1.0), Tol::witness());
                let face = low_y(&yf);
                for nth in [0usize, 1] {
                    let at = |h: f64, dx: f64| {
                        read_nth((&yf, face), &circle(h, dx), (turn - 0.5, turn + 0.5), nth)
                    };
                    let centre = at(hh, 0.0);
                    let line = |r: &Option<Read>| {
                        r.as_ref().map_or("-".to_string(), |r| {
                            format!("{}/{}", r.side, r.undecided.len())
                        })
                    };
                    write!(out, "h{h} a{a:?} b{b:?} n{nth} f64={}", line(&centre)).unwrap();
                    for (wh, wx) in [
                        (0.0, 0.0),
                        (0.02, 0.0),
                        (0.5, 0.0),
                        (3.0, 0.0),
                        (0.0, 0.2 * zero / c),
                        (0.0, 2.0 * zero / c),
                    ] {
                        let (hb, xb) = (
                            Interval::from_bounds(hh - wh * zero, hh + wh * zero),
                            Interval::from_bounds(-wx, wx),
                        );
                        let run = (
                            Interval::from_f64(turn - 0.5),
                            Interval::from_f64(turn + 0.5),
                        );
                        let boxed = read_nth((&yi, face), &circle(hb, xb), run, nth);
                        write!(out, " [{}]", line(&boxed)).unwrap();
                        let Some(bx) = boxed else { continue };
                        n += 1;
                        if !definite(&bx.side) {
                            continue;
                        }
                        if !bx.undecided.is_empty() {
                            esc_answer += 1;
                            continue;
                        }
                        // Members.
                        for i in 0..5 {
                            for j in 0..5 {
                                let f = |k: i32| f64::from(k) / 2.0 - 1.0;
                                if let Some(m) = at(hh + f(i) * wh * zero, f(j) * wx) {
                                    if m.side != bx.side && definite(&m.side) || !definite(&m.side)
                                    {
                                        unsound += 1;
                                        write!(out, " UNSOUND({} at {},{})", m.side, f(i), f(j))
                                            .unwrap();
                                    }
                                }
                            }
                        }
                        if let Some(ce) = &centre {
                            if ce.verdicts != bx.verdicts {
                                parted += 1;
                                let k = ce
                                    .verdicts
                                    .iter()
                                    .zip(&bx.verdicts)
                                    .position(|(a, b)| a != b)
                                    .unwrap_or(ce.verdicts.len().min(bx.verdicts.len()));
                                let nm = |v: &[Verdict]| {
                                    v.get(k).map_or("end".into(), |v| {
                                        format!("{}:{:?}", v.predicate, v.sign)
                                    })
                                };
                                *parted_by
                                    .entry(format!(
                                        "wh{wh} wx{:.1e}zero {} vs {}",
                                        wx * c / zero,
                                        nm(&ce.verdicts),
                                        nm(&bx.verdicts)
                                    ))
                                    .or_default() += 1;
                                write!(out, " PARTED").unwrap();
                            } else {
                                certified += 1;
                            }
                        }
                    }
                    out.push('\n');
                }
            }
        }
    }
    print!("{out}");
    println!(
        "read {n}; same record {certified}; parted {parted}; answered over an escalation {esc_answer}; unsound {unsound}"
    );
    for (k, v) in parted_by {
        println!("  {v:4} {k}");
    }
}

/// One shallow crossing, the trim edge placed over a sweep of distances past it, the tilt boxed.
#[test]
#[ignore = "a review sweep: prints, and pins nothing"]
fn review_sweep_one_crossing_tilt_boxed() {
    let zero = band().zero();
    let (mut n, mut same, mut parted, mut esc, mut refused, mut unsound) = (0, 0, 0, 0, 0, 0);
    let mut out = String::new();
    for sine in [1e-3, 1e-1, 0.6, 1.0] {
        for k in 0..60 {
            let over = 10.0 * 1.12f64.powi(k); // zero bands of height at the edge
            let hi = over * zero / sine;
            if hi > 0.9 {
                continue;
            }
            let yf: Body<f64> =
                crate::test_support::brick((-1.0, hi), (0.0, 1.0), (-1.0, 1.0), Tol::witness());
            let yi: Body<Interval> =
                crate::test_support::brick((-1.0, hi), (0.0, 1.0), (-1.0, 1.0), Tol::witness());
            let face = low_y(&yf);
            for (rel, len) in [
                (0.05, 0.3),
                (0.05, 0.37),
                (0.05, 0.5),
                (0.001, 0.3),
                (0.001, 0.37),
                (0.001, 0.5),
            ] {
                let mk = |s: Interval| {
                    Curve3::Line(geom::Line {
                        origin: Point3::origin(),
                        dir: geom::stated_direction(Vec3::new(
                            (1.0f64 - sine * sine).max(0.0).sqrt(),
                            sine,
                            0.0,
                        ))
                        .fixture_at(|x: f64| if x == sine { s } else { Interval::from_f64(x) }),
                    })
                };
                let line = Curve3::Line(geom::Line {
                    origin: Point3::origin(),
                    dir: geom::stated_direction(Vec3::new(
                        (1.0f64 - sine * sine).max(0.0).sqrt(),
                        sine,
                        0.0,
                    )),
                });
                if sine == 1.0 {
                    continue;
                }
                let c = read_nth((&yf, face), &line, (-len, len), 0).unwrap();
                let Some(b) = read_nth(
                    (&yi, face),
                    &mk(Interval::from_bounds(
                        sine * (1.0 - rel),
                        sine * (1.0 + rel),
                    )),
                    (Interval::from_f64(-len), Interval::from_f64(len)),
                    0,
                ) else {
                    continue;
                };
                n += 1;
                if !definite(&b.side) {
                    refused += 1;
                    continue;
                }
                if b.side != c.side {
                    unsound += 1;
                }
                if !b.undecided.is_empty() {
                    esc += 1;
                    writeln!(out, "ESC sine {sine} over {over:.1} rel {rel} len {len}: box {} undecided {:?}; f64 {} undecided {:?}", b.side, b.undecided, c.side, c.undecided).unwrap();
                    continue;
                }
                if c.verdicts == b.verdicts {
                    same += 1;
                } else {
                    parted += 1;
                    writeln!(out, "PARTED sine {sine} over {over:.1} rel {rel} len {len}: {} f64 {:?}, box {:?}", b.side, c.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>(), b.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>()).unwrap();
                }
            }
        }
    }
    println!(
        "one crossing: {n} read; same {same}; parted {parted}; escalated {esc}; refused {refused}; unsound {unsound}"
    );
    print!("{out}");
}
