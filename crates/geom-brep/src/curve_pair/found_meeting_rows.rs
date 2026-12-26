//! **A meeting the span ends found is not solved for again where it is
//! the only one, and a second one never goes unread** (`pose`'s module
//! docs, "A found meeting that is all of them"): a circle's or an
//! ellipse's arc and a line with one end on the other, at `f64`,
//! `Interval` and over a box.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/curve_pair.rs",
];

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, MarginDiag, ParamSymbol, Point3, Real, Sign, Size, Sym, SymBudget, SymRules,
    UnitVec3, Vec3,
};
use test_utils::fuzz::{self, Rng};

use super::pose::EdgePairPose;
use super::{
    Candidate, Found, Hit, MeetRefusal, Meeting, Meetings, Ring, Span, WindowBound, WindowSpans,
    meet, meet_by_route, posed, ring,
};

type Boxed = Sym<Interval>;
type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;

const Z: f64 = 1e-9;
const E: f64 = 1e-8;

fn band() -> Band {
    Band::new(Z, E).unwrap()
}

fn v<T: Real>([x, y, z]: [f64; 3]) -> Vec3<T> {
    Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
}

/// The circle about `(x, y, 0)` in `z = 0`, its angle from `+x` toward `+y`.
fn circle<T: Real>(x: T, y: T, r: T) -> Curve3<T> {
    let at = Frame::new(
        Point3::new(x, y, T::zero()),
        v([0.0, 0.0, 1.0]),
        v([1.0, 0.0, 0.0]),
    );
    Curve3::Circle(Circle::new(at, Size::fixture(r)))
}

fn line<T: Real>(origin: Point3<T>, dir: [f64; 3]) -> Curve3<T> {
    Curve3::line(origin, UnitVec3::squared(v(dir)))
}

/// `f` at `c ± h`, in a session at the drive's shipped dials.
fn over_a_box<R>(c: f64, h: f64, f: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (c - h, c + h);
    with_session_rules(budget, SymRules::shipped(), || {
        let p = Interval::from_bounds(lo, hi);
        f(Sym::param_over(ParamSymbol::new(1), p, lo, hi))
    })
    .0
}

/// [`meet`] in both orders, each with the escalations it left.
fn both<T: StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
) -> [(Met<T>, Vec<geom_core::Predicate>); 2] {
    [(a, b), (b, a)].map(|(a, b)| {
        let bracket = Bracket::open();
        let met = meet(a, b, band());
        let log = bracket.finish();
        (met, log.escalations.iter().map(|e| e.predicate()).collect())
    })
}

/// One meeting and nothing left open, in both orders.
fn is_one<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>, label: &str) {
    for (met, open) in both(a, b) {
        let n = met.as_ref().map(|m| m.points.len());
        assert!(matches!(n, Ok(1)), "{label}: one meeting, read {met:?}");
        assert!(open.is_empty(), "{label}: nothing left undecided, {open:?}");
    }
}

/// A fillet's arc on `[π, 3π/2]` of radius `r`, its centre `(3, r)`, and
/// the leg along `y = 0` it leaves at `(3, 0)`, tangent there.
fn tangent_leg<T: StoresFoot>(r: T) -> (Curve3<T>, Curve3<T>) {
    let k = T::from_f64;
    let from = Point3::new(k(3.0), k(0.0), k(0.0));
    (circle(k(3.0), r, r), line(from, [1.0, 0.0, 0.0]))
}

/// **A tangent joint is one meeting at every width of its radius.** Red
/// where the pose solves for the found meeting again: its reflection is
/// itself a turn on, and over a box the stretch about it reads ten half
/// turns wide (`EdgePairPose::LevelArc`).
#[test]
fn a_tangent_joint_is_one_meeting_over_a_box_of_its_radius() {
    let (a, l) = tangent_leg(0.5_f64);
    is_one(
        &Span::new(&a, (PI, 1.5 * PI)),
        &Span::new(&l, (0.0, 2.0)),
        "f64",
    );
    for h in [1e-6, 5e-5, 1e-3, 1e-2] {
        over_a_box(0.5, h, |r| {
            let (a, l) = tangent_leg(r);
            let leg = Span::new(&l, (Boxed::zero(), Boxed::from_f64(2.0)));
            let arc = (Boxed::from_f64(PI), Boxed::from_f64(1.5 * PI));
            is_one(&Span::new(&a, arc), &leg, &format!("r ± {h:e}"));
        });
    }
}

/// **An edge standing on an arc's end is one meeting at every width of
/// where it stands.** Red where the crossing is polished again: the
/// distance from the pair to the crossing is as wide as the box, and the
/// basin is not proved (`EdgePairPose::Basin`).
#[test]
fn an_edge_standing_on_an_arcs_end_is_one_meeting_over_a_box() {
    fn stands<T: StoresFoot>(x: T) -> (Curve3<T>, Curve3<T>) {
        let k = T::from_f64;
        let foot = Point3::new(x + k(0.5), k(1.0), k(0.0));
        (circle(x, k(1.0), k(0.5)), line(foot, [0.0, 0.0, 1.0]))
    }
    let (a, l) = stands(2.0_f64);
    is_one(
        &Span::new(&a, (0.0, FRAC_PI_2)),
        &Span::new(&l, (0.0, 1.0)),
        "f64",
    );
    for h in [1e-6, 1e-4, 1e-2] {
        over_a_box(2.0, h, |x| {
            let k = Boxed::from_f64;
            let (a, l) = stands(x);
            is_one(
                &Span::new(&a, (k(0.0), k(FRAC_PI_2))),
                &Span::new(&l, (k(0.0), k(1.0))),
                &format!("x ± {h:e}"),
            );
        });
    }
}

/// A chord of the circle of radius `r` about the origin whose middle lies
/// `sag` inside it, from one end `J` on for `past` of its length, and the
/// circle's span from `J` short of a turn, so that both meetings lie on
/// both.
fn chord<T: StoresFoot>(r: T, sag: T, past: f64) -> (Curve3<T>, Curve3<T>, T) {
    let k = T::from_f64;
    let half = (sag * (r + r - sag)).sqrt();
    let from = Point3::new(T::zero() - half, r - sag, T::zero());
    (
        circle(k(0.0), k(0.0), r),
        line(from, [1.0, 0.0, 0.0]),
        half * k(2.0 * past),
    )
}

/// **A chord's second meeting beside a found one is never passed over.**
/// The chord's middle lies `sag` off the circle: past the escalation the
/// two are two meetings (C5), so exactly one is a wrong answer, at small
/// circles where they stand a few `E` apart as at large. Red where the
/// reading leaves out how far the reflection runs.
#[test]
fn a_chords_second_meeting_is_found_or_refused() {
    let mut found = 0;
    for r in [2.0, 0.5, 1e-3, 1e-5, 1e-6, 1e-7] {
        for times in [1.5, 2.0, 3.0, 5.0, 10.0, 100.0, 1e4] {
            let sag: f64 = times * E;
            if sag > 0.9 * r {
                continue;
            }
            let (c, l, run) = chord(r, sag, 1.5);
            let from = (r - sag).atan2(-(sag * (2.0 * r - sag)).sqrt());
            for (met, _) in both(
                &Span::new(&c, (from - 0.9 * TAU, from)),
                &Span::new(&l, (0.0, run)),
            ) {
                let label = format!("r {r:e}, {times} E deep");
                match met {
                    Ok(met) => {
                        assert_eq!(met.points.len(), 2, "{label}");
                        found += 1;
                    }
                    Err(refusal) => assert!(
                        r < 1e-4 || times <= 2.0,
                        "{label}: a plain chord reads: {refusal:?}"
                    ),
                }
            }
        }
    }
    assert!(found > 20, "{found} read");
}

/// **Over a box as at each member**: a chord whose depth is boxed about a
/// depth past the band is two meetings or a refusal, never one.
#[test]
fn a_chords_second_meeting_is_found_or_refused_over_a_box() {
    for (deep, h) in [(3e-8, 1e-8), (1e-6, 5e-7), (1e-4, 5e-5), (1e-2, 1e-3)] {
        over_a_box(deep, h, |sag| {
            let k = Boxed::from_f64;
            let (c, l, run) = chord(k(0.5), sag, 1.5);
            for (met, open) in both(
                &Span::new(&c, (k(-1.5 * PI), k(0.55 * PI))),
                &Span::new(&l, (k(0.0), run)),
            ) {
                let n = met.map_or(0, |m| m.points.len());
                assert!(n != 1, "{deep:e} ± {h:e}: one meeting, open {open:?}");
            }
        });
    }
}

/// **A box that runs from a tangent to a crossing is not one meeting**:
/// the line leaves the circle's end turned in by `0` to `1e-3`, so its
/// members have one meeting or two. Red where an undecided reading of the
/// found one is taken for its answer.
#[test]
fn a_box_from_a_tangent_to_a_crossing_is_refused() {
    over_a_box(5e-4, 5e-4, |t| {
        let k = Boxed::from_f64;
        let (sin, cos) = t.sin_cos();
        let from = Point3::new(k(0.5), k(0.0), k(0.0));
        let dir = UnitVec3::squared(Vec3::new(k(0.0) - sin, cos, k(0.0)));
        let (c, l) = (circle(k(0.0), k(0.0), k(0.5)), Curve3::line(from, dir));
        for (met, open) in both(
            &Span::new(&c, (k(0.0), k(3.0))),
            &Span::new(&l, (k(0.0), k(1.0))),
        ) {
            assert!(met.is_err(), "{met:?}");
            assert!(!open.is_empty(), "the box is left to split");
        }
    });
}

/// **The steepest slope the one stretch is read at.** A line through the
/// circle's end at `ν` to its plane, running in the plane's tangent there:
/// steep, the found meeting is all of them; at a tenth of a degree the
/// inequality is false, the crossing is polished, and the reading leaves no
/// verdict. Red where the inequality is dropped, or its verdict kept.
#[test]
fn a_shallow_crossing_is_solved_for() {
    let asked = |nu: f64| {
        let c = circle(0.0, 0.0, 0.5);
        let l = line(
            Point3::new(0.5, 0.0, 0.0),
            [0.0, (1.0 - nu * nu).sqrt(), nu],
        );
        let bracket = Bracket::open();
        let met = meet_by_route(
            &Span::new(&c, (0.0, FRAC_PI_2)),
            &Span::new(&l, (0.0, 1.0)),
            band(),
        );
        assert!(met.map_or(true, |m| m.points.len() == 1));
        let log = bracket.finish();
        let signs: Vec<_> = log
            .verdicts
            .iter()
            .filter(|v| v.predicate == EdgePairPose::FoundOne.erased())
            .map(|v| v.sign)
            .collect();
        assert!(
            matches!(signs[..], [] | [Sign::Positive]),
            "ν = {nu}: a reading that does not answer leaves nothing: {signs:?}"
        );
        !signs.is_empty()
    };
    assert!(asked(1.0) && asked(0.1) && asked(0.01));
    assert!(!asked(0.002) && !asked(1e-4));
}

/// **What the first reading leaves open is not left on the log.** An end
/// on the circle, the line turned `3e-9` off the tangent there: the found
/// meeting's reflection is `4.7` of the zero off it, in the band's gap, so
/// the pose solves, and its reflection rings. Red where the abandoned
/// reading's escalation stays beside the answer.
#[test]
fn an_abandoned_first_reading_leaves_no_escalation() {
    let c = circle(0.0, 0.0, 0.5);
    for turn in [3e-9_f64, -3e-9] {
        let from = Point3::new(0.5, 0.0, 0.0);
        let l = line(from, [turn.sin(), turn.cos(), 0.0]);
        let (a, b) = (Span::new(&c, (0.0, FRAC_PI_2)), Span::new(&l, (0.0, 1.0)));
        for (met, open) in both(&a, &b) {
            let n = met.as_ref().map(|m| m.points.len());
            assert!(matches!(n, Ok(1)), "turned {turn:e}: {met:?}");
            assert!(
                !open.contains(&EdgePairPose::FoundRun.erased()),
                "turned {turn:e}: {open:?}"
            );
        }
    }
}

/// **A leaning crossing whose end stands off the circle is its one
/// meeting**: the line starts `0.8` of the zero outside and passes in at
/// under a degree to the plane and to the tangent, so its nearest point is
/// off its end. The two are within the zero over one stretch, which the end
/// lies on (C5). Red where the crossing is polished to a second point of
/// that stretch, which then escalates (`MeetRead::Stretch`).
#[test]
fn a_leaning_crossing_off_its_end_is_one_meeting() {
    let r = 7.626484754803153e-1;
    let (turn, tilt) = (7.298177011422868e-3_f64, 1.4977396925128016e-2_f64);
    let dir = [
        -turn.sin() * tilt.cos(),
        turn.cos() * tilt.cos(),
        tilt.sin(),
    ];
    let from = Point3::new(r + 0.8 * Z, 0.0, 0.0);
    // The line within the zero of the circle: from its end on, in one run.
    let within = |i: u32| off(r, from, Vec3::from_array(dir), f64::from(i) * 1e-10) <= Z;
    let run = (0..=100_000).take_while(|&i| within(i)).count();
    assert!(run > 0 && (0..=100_000).skip(run).all(|i| !within(i)));
    let (c, l) = (circle(0.0, 0.0, r), line(from, dir));
    is_one(
        &Span::new(&c, (0.0, 0.999 * TAU)),
        &Span::new(&l, (0.0, 1.0)),
        "leaning",
    );
}

/// The ellipse about the origin in `z = 0`, `a` along `x`.
fn ellipse<T: Real>(a: f64, b: f64) -> Curve3<T> {
    let (o, size) = (T::zero(), |x| Size::fixture(T::from_f64(x)));
    let at = Frame::new(Point3::new(o, o, o), v([0.0, 0.0, 1.0]), v([1.0, 0.0, 0.0]));
    Curve3::Ellipse(Ellipse::new(at, size(a), size(b)))
}

/// The meetings of `conic` over `arc`, one end of it at `(at, 0)`, with the
/// line through that end in the tangent there, `tilt` out of the plane.
/// `None` where it refuses.
fn beside<T: StoresFoot>(conic: &Curve3<T>, at: f64, arc: (T, T), tilt: f64) -> Option<usize> {
    let k = T::from_f64;
    let from = Point3::new(k(at), T::zero(), T::zero());
    let l = line(from, [0.0, tilt.cos(), tilt.sin()]);
    let arc = Span::new(conic, arc);
    meet(&arc, &Span::new(&l, (k(-0.08), k(0.08))), band())
        .ok()
        .map(|m| m.points.len())
}

/// Nearly a turn from the conic's end at the angle zero, short by `gap`.
fn round_to<T: Real>(gap: T) -> (T, T) {
    (T::zero(), T::from_f64(TAU) - gap)
}

/// **An arc come round to a boxed gap is not one meeting**: an ellipse's
/// arc runs from its vertex to within the gap of it, the line crossing at
/// the vertex at a degree and a half. At the gap's narrow end the arc's two
/// ends are one meeting, at its wide end two, so the second end's ring is
/// open and it is held. Red where such an end is passed over.
#[test]
fn an_ellipse_come_round_to_a_boxed_gap_is_not_one_meeting() {
    let (a, b, tilt) = (27.78576550413983, 0.2882194814065944, 0.0256);
    let mid = TAU - 6.283185231764024;
    let (lo, hi) = (mid - 5.29e-8, mid + 5.29e-8);
    let member = |gap: f64| beside::<f64>(&ellipse(a, b), a, round_to(gap), tilt);
    assert_eq!((member(lo), member(hi)), (Some(1), Some(2)), "the members");
    let boxed = over_a_box(mid, 5.29e-8, |gap| {
        beside(&ellipse(a, b), a, round_to(gap), tilt)
    });
    assert_eq!(boxed, None, "a box whose members part is refused");
}

/// **An end held undecided leaves the list short**: the same ellipse run
/// the other way, so the moving end is read first, reads neither on nor
/// off, and is held with no ring open. Red where the held end does not
/// refuse the pair.
#[test]
fn an_end_held_undecided_leaves_the_list_short() {
    let (a, b, tilt) = (27.78576550413983, 0.2882194814065944, 0.0256);
    let (lo, hi) = (0.9 * E / b, 3.0 * E / b);
    let member = |gap: f64| beside::<f64>(&ellipse(a, b), a, (gap - TAU, 0.0), tilt);
    assert_eq!((member(lo), member(hi)), (Some(1), Some(2)), "the members");
    let boxed = over_a_box(0.5 * (lo + hi), 0.5 * (hi - lo), |gap| {
        let arc = (gap - Boxed::from_f64(TAU), Boxed::zero());
        beside(&ellipse(a, b), a, arc, tilt)
    });
    assert_eq!(boxed, None, "a box whose members part is refused");
}

/// **The same on a circle**, in the tangent and across. Red where a ring
/// left open is read as the found meeting's.
#[test]
fn a_circle_come_round_to_a_boxed_gap_is_not_one_meeting() {
    for (tilt, lo, hi) in [(0.0, 1e-8, 1e-7), (0.02, 1e-8, 9e-8)] {
        let c = circle(0.0, 0.0, 0.5);
        let member = |gap: f64| beside::<f64>(&c, 0.5, round_to(gap), tilt);
        assert_eq!((member(lo), member(hi)), (Some(1), Some(2)), "{tilt}");
        let boxed = over_a_box(0.5 * (lo + hi), 0.5 * (hi - lo), |gap| {
            let k = Boxed::from_f64;
            beside(&circle(k(0.0), k(0.0), k(0.5)), 0.5, round_to(gap), tilt)
        });
        assert_eq!(boxed, None, "tilt {tilt}: the members part");
    }
}

/// The meetings of the circle of radius 0.5 about the origin with one of
/// radius `r` through its end `J = (0.5, 0)` and held there, its centre at
/// `J + r·(cos t, sin t)`, in both orders. `None` where a reading refuses.
fn hinged<T: StoresFoot>(r: f64, t: T) -> [Option<usize>; 2] {
    let k = T::from_f64;
    let (sin, cos) = (t.sin(), t.cos());
    let fixed = circle(k(0.0), k(0.0), k(0.5));
    let centre = Point3::new(k(0.5) + k(r) * cos, k(r) * sin, k(0.0));
    let x = Vec3::new(-cos, -sin, k(0.0));
    let z = v([0.0, 0.0, 1.0]);
    let turned = Curve3::Circle(Circle::new(Frame::new(centre, z, x), Size::fixture(k(r))));
    let (a, b) = (
        Span::new(&fixed, (k(0.0), k(3.0))),
        Span::new(&turned, (k(-3.0), k(0.0))),
    );
    let count = |p: &Span<'_, T>, q: &Span<'_, T>| meet(p, q, band()).ok().map(|m| m.points.len());
    [count(&a, &b), count(&b, &a)]
}

/// **Two circles boxed from a tangent to a crossing refuse**: held
/// together at an end of each and turned about it, they kiss there at one
/// member and meet a second time at another, nearer the first than the box
/// tells. Red where a ring left open is read as the found meeting's.
#[test]
fn two_circles_boxed_from_a_kiss_to_a_crossing_refuse() {
    for hi in [1e-3, 1e-1] {
        assert_eq!(hinged(0.3, 0.0_f64), [Some(1); 2], "the kiss");
        assert_eq!(hinged(0.3, hi), [Some(2); 2], "{hi}: the crossing");
        for lo in [0.0, 1e-9] {
            let boxed = over_a_box(0.5 * (lo + hi), 0.5 * (hi - lo), |t| hinged(0.3, t));
            assert_eq!(boxed, [None; 2], "[{lo}, {hi}]");
        }
    }
}

/// A list with one meeting on it, at the origin.
fn found_at_the_origin() -> Found<Boxed> {
    let on = Hit::On {
        t: Boxed::zero(),
        margin: MarginDiag::value(0.0),
    };
    let mut found = Found::default();
    found.points.push(Meeting {
        point: Point3::origin(),
        on_a: on,
        on_b: on,
        kind: super::MeetingKind::Undecided,
    });
    found
}

/// **A candidate in an open ring is held or off a span, by either door**,
/// so an end a ring leaves out refuses the pair: the found meeting is the
/// origin of the line along `x`, the candidate a line's own crossing of it
/// at `p` in `[0, 1e-3]`, or that line's point a metre over it. The window
/// states a floor that clears nothing. Red where the candidate is dropped
/// with nothing held.
#[test]
fn a_candidate_in_an_open_ring_is_held_or_off() {
    let whole = |height: f64, windowed: bool| {
        over_a_box(5e-4, 5e-4, |p| {
            let k = Boxed::from_f64;
            let x = line(Point3::origin(), [1.0, 0.0, 0.0]);
            let y = line(Point3::new(p, k(0.0), k(height)), [0.0, 1.0, 0.0]);
            let (a, b) = (
                Span::new(&x, (k(-1.0), k(1.0))),
                Span::new(&y, (k(-1.0), k(1.0))),
            );
            let mut found = found_at_the_origin();
            let c = Candidate {
                point: Point3::new(p, k(0.0), k(0.0)),
                ta: p,
                tb: k(0.0),
                bound: windowed.then(|| WindowBound {
                    floor: k(f64::NEG_INFINITY),
                    reach: k(f64::INFINITY),
                    bend: k(f64::INFINITY),
                    members: Boxed::from_f64(f64::INFINITY),
                    spans: WindowSpans::Held,
                }),
                root: crate::curve_pair::Root::Own,
            };
            posed(&mut found, &a, &b, c, band());
            (found.points.len(), found.held.is_empty())
        })
    };
    assert_eq!(whole(0.0, false), (1, false), "read as a point, on both");
    assert_eq!(whole(0.0, true), (1, false), "read as a pair, on both");
    assert_eq!(whole(1.0, false), (1, true), "read as a point, off one");
    assert_eq!(whole(1.0, true), (1, false), "a window nothing clears");
}

/// **A ring reads the same in either order of its meetings**: a point at one
/// and at an open distance from another is in the ring, and the open
/// distance leaves no escalation where the other answers it. Red where the
/// first open distance answers, and where its escalation stays on the log.
#[test]
fn a_ring_is_read_past_an_open_distance() {
    over_a_box(5e-4, 5e-4, |p| {
        let k = Boxed::from_f64;
        let at = |x| Point3::new(x, k(0.0), k(0.0));
        for found in [[at(p), at(k(0.0))], [at(k(0.0)), at(p)]] {
            let bracket = Bracket::open();
            let ring = ring(found, Point3::origin(), band());
            let left = bracket.finish().escalations.len();
            assert!(matches!(ring, Ring::In(_)), "{ring:?}");
            assert_eq!(left, 0, "an answered ring leaves nothing open");
        }
    });
}

/// **An open ring stays on the log only where the pair refuses on it**: the
/// line's own crossing at `p` in `[0, 1e-3]` from the found meeting, on both
/// spans and held, or a metre over the other and off it, as a point and as a
/// pair whose window clears it. Red where the open distance is on the log
/// before the reading that decides past it, and where a held one is on none.
#[test]
fn an_open_ring_passed_leaves_no_escalation() {
    let left = |height: f64, floor: Option<f64>| {
        over_a_box(5e-4, 5e-4, |p| {
            let k = Boxed::from_f64;
            let x = line(Point3::origin(), [1.0, 0.0, 0.0]);
            let y = line(Point3::new(p, k(0.0), k(height)), [0.0, 1.0, 0.0]);
            let whole = (k(-1.0), k(1.0));
            let (a, b) = (Span::new(&x, whole), Span::new(&y, whole));
            let mut found = found_at_the_origin();
            let c = Candidate {
                point: Point3::new(p, k(0.0), k(0.0)),
                ta: p,
                tb: k(0.0),
                bound: floor.map(|floor| WindowBound {
                    floor: k(floor),
                    reach: k(f64::INFINITY),
                    bend: k(f64::INFINITY),
                    members: Boxed::from_f64(f64::INFINITY),
                    spans: WindowSpans::Held,
                }),
                root: crate::curve_pair::Root::Own,
            };
            let bracket = Bracket::open();
            posed(&mut found, &a, &b, c, band());
            let same = |e: &geom_core::k_stats::Escalation| {
                e.source.predicate == Some(super::MeetRead::Same.erased())
            };
            let log = bracket.finish().escalations;
            (found.held.len(), log.iter().filter(|e| same(e)).count())
        })
    };
    assert_eq!(left(0.0, None), (1, 1), "on both spans");
    assert_eq!(left(1.0, None), (0, 0), "off one");
    assert_eq!(left(1.0, Some(0.5)), (0, 0), "its window clears it");
}

/// Whether `row` answered `sign` for the line through the conic's vertex
/// `(at, 0)`, `turn` in the plane off the tangent and `tilt` out of it.
fn answered(
    conic: &Curve3<f64>,
    at: f64,
    [turn, tilt]: [f64; 2],
    row: geom_core::Predicate,
    sign: Sign,
) -> bool {
    let (st, ct) = turn.sin_cos();
    let (sl, cl) = tilt.sin_cos();
    let l = line(Point3::new(at, 0.0, 0.0), [-st * cl, ct * cl, sl]);
    let bracket = Bracket::open();
    let _ = meet_by_route(
        &Span::new(conic, (0.0, 1.5)),
        &Span::new(&l, (0.0, 1.0)),
        band(),
    );
    let log = bracket.finish();
    log.verdicts
        .iter()
        .any(|v| v.predicate == row && v.sign == sign)
}

/// **The crossing reads an ellipse by its tightest bend**, `a/b²`, at
/// either side of `ν²/(2κ) = e + 2e/ν`. Red where the bend is read by the
/// greatest speed or off a semi-axis, or either side is loosened by two.
#[test]
fn a_crossing_is_steep_enough_by_the_ellipses_tightest_bend() {
    let (a, b) = (2.0_f64, 0.1_f64);
    // ν³ = 4eκ, but for the term `e` beside `2e/ν`.
    let edge = (4.0 * E * a / (b * b)).cbrt();
    let one = |nu: f64| {
        let at = [0.0, nu.asin()];
        let row = EdgePairPose::FoundOne.erased();
        answered(&ellipse(a, b), a, at, row, Sign::Positive)
    };
    assert!(one(1.1 * edge), "steeper");
    assert!(!one(0.9 * edge), "shallower");
}

/// **The crossing's bound counts the escalation beside its run**: a line
/// square to the plane of a circle a few escalations across, at either side
/// of `r/2 = 3e`. Red where the bound is `2e/|ν|` alone.
#[test]
fn a_crossing_counts_the_escalation_beside_its_run() {
    let one = |r: f64| {
        let (c, square) = (circle(0.0, 0.0, r), [0.0, FRAC_PI_2]);
        answered(
            &c,
            r,
            square,
            EdgePairPose::FoundOne.erased(),
            Sign::Positive,
        )
    };
    assert!(one(7.0 * E), "wider");
    assert!(!one(5.0 * E), "tighter");
}

/// **The run is read by the greatest speed over the residual's swing**, not
/// by the slope alone: at an ellipse's flat vertex the two are `20` apart.
/// On a circle they are equal, so no circle's row can tell.
#[test]
fn a_found_run_counts_an_ellipses_speed_over_its_swing() {
    let (near, far) = (0.1_f64, 2.0_f64);
    let zero = |run: f64| {
        // The angle turns `far/near` faster than the line does there.
        let turn = [run * near / (PI * far * far), 0.0];
        let row = EdgePairPose::FoundRun.erased();
        answered(&ellipse(near, far), near, turn, row, Sign::Zero)
    };
    assert!(zero(0.7 * Z), "inside the zero");
    assert!(!zero(1.4 * Z), "past it");
}

/// **Beside the crossing's threshold a box leaves its member's record**: the
/// member is shown to have no other meeting by `EdgePairPose::FoundOne`, the
/// box straddles that reading and solves, and both read the one meeting. Red
/// where the route is on the log.
#[test]
fn both_runs_leave_one_record_beside_the_crossings_threshold() {
    fn read<T: StoresFoot>(tilt: T) -> (Option<usize>, Vec<(geom_core::Predicate, Sign)>, usize) {
        let k = T::from_f64;
        let from = Point3::new(k(0.5), k(0.0), k(0.0));
        let dir = Vec3::new(k(0.0), (k(1.0) - tilt.powi(2)).sqrt(), tilt);
        let l = Curve3::line(from, UnitVec3::squared(dir));
        let c = circle(k(0.0), k(0.0), k(0.5));
        let (arc, run) = ((k(0.0), k(1.5)), (k(0.0), k(0.5)));
        let bracket = Bracket::open();
        let met = meet(&Span::new(&c, arc), &Span::new(&l, run), band());
        let log = bracket.finish();
        let verdicts = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        let met = met.ok().map(|m| m.points.len());
        (met, verdicts, log.escalations.len())
    }
    // Just steep enough: `ν³ = 4eκ` is the threshold.
    let steep = 1.005 * (4.0 * E / 0.5_f64).cbrt();
    let member = read(steep);
    let boxed = over_a_box(steep, 0.01 * steep, read);
    assert_eq!((member.0, member.2), (Some(1), 0), "the member answers");
    assert_eq!((boxed.0, boxed.2), (Some(1), 0), "and so does the box");
    assert_eq!(boxed.1, member.1, "one record");
}

/// **The run in the plane counts `π` and the conic's speed**: through a
/// vertex at a turn `δ` off the tangent the run is `π·|C′|max·sin δ`, held
/// within the zero. Red where either factor is dropped or loosened.
#[test]
fn a_found_run_counts_its_arc_in_metres() {
    let zero = |r: f64, run: f64| {
        let turn = run / (PI * r);
        let row = EdgePairPose::FoundRun.erased();
        answered(&circle(0.0, 0.0, r), r, [turn, 0.0], row, Sign::Zero)
    };
    for r in [0.01, 0.5, 20.0] {
        assert!(zero(r, 0.7 * Z), "{r}: inside the zero");
        assert!(!zero(r, 1.4 * Z), "{r}: past it");
    }
}

/// **A thin ellipse's vertex, crossed steeply, is one meeting at `f64`**:
/// its bend there is as tight as `5e6`, so the polish of the found end
/// proves no basin. Red where the crossing is solved for again.
#[test]
fn a_line_through_a_thin_ellipses_vertex_is_one_meeting() {
    let (a, b) = (1.2965348226091486e-1, 1.6650699454659256e-4);
    let (turn, tilt) = (1.6651033607107822e-3_f64, 9.205555572881144e-1_f64);
    let dir = [
        -turn.sin() * tilt.cos(),
        turn.cos() * tilt.cos(),
        tilt.sin(),
    ];
    is_one(
        &Span::new(&ellipse(a, b), (0.0, 6.276902121872407)),
        &Span::new(&line(Point3::new(a, 0.0, 0.0), dir), (0.0, a)),
        "a thin ellipse",
    );
}

/// The distances from `p + u·s` to the circle of radius `r` about the
/// origin in `z = 0`.
fn off(r: f64, p: Point3<f64>, u: Vec3<f64>, s: f64) -> f64 {
    let q = p + u * s;
    (q.x.hypot(q.y) - r).hypot(q.z)
}

/// The stretches of the line's run `[0, len]` within the zero of the
/// circle, and whether each two are parted past the escalation, on a grid
/// refined at its every least.
fn stretches(r: f64, p: Point3<f64>, u: Vec3<f64>, len: f64) -> usize {
    const N: usize = 4000;
    let g = |s: f64| off(r, p, u, s);
    // Finest beside the planted end, where a near second lies.
    let at = |i: usize| len * (i as f64 / N as f64).powi(4);
    let mut least = Vec::new();
    for i in 0..=N {
        let (a, b) = (at(i.saturating_sub(1)), at((i + 1).min(N)));
        if g(at(i)) <= g(a) && g(at(i)) <= g(b) {
            let (mut a, mut b) = (a, b);
            for _ in 0..200 {
                let (x, y) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                if g(x) < g(y) { b = y } else { a = x }
            }
            let s = 0.5 * (a + b);
            if g(s) <= 0.5 * Z {
                least.push(s);
            }
        }
    }
    let mut n = usize::from(!least.is_empty());
    for w in least.windows(2) {
        let most = (0..=64).map(|i| g(w[0] + (w[1] - w[0]) * f64::from(i) / 64.0));
        n += usize::from(most.fold(0.0, f64::max) > 1.5 * E);
    }
    n
}

/// **A line planted on a circle, against a dense grid**: a counterexample
/// search over the second meetings a found one could hide. The circle's
/// radius runs from metres to a few escalations, the line leaves the
/// planted end at any slope to the plane and any angle to the tangent,
/// both often small. Fewer meetings read than the grid's stretches parted
/// past the escalation is a second meeting passed over.
#[test]
fn a_planted_end_hides_no_second_meeting() {
    let mut rng = fuzz::start("a_planted_end_hides_no_second_meeting");
    let mut two = 0;
    for draw in 0..fuzz::scaled(150) {
        let small = |rng: &mut Rng, far: f64| {
            let s = if rng.below(2) == 0 { -1.0 } else { 1.0 };
            s * 10f64.powf(rng.range(-6.0, 0.0)) * far
        };
        let r = 10f64.powf(rng.range(-7.0, 0.5));
        let turn = small(&mut rng, FRAC_PI_2);
        let tilt = if rng.below(3) == 0 {
            0.0
        } else {
            small(&mut rng, FRAC_PI_2)
        };
        let u = Vec3::new(
            -turn.sin() * tilt.cos(),
            turn.cos() * tilt.cos(),
            tilt.sin(),
        );
        let p = Point3::new(r, 0.0, 0.0);
        let len = 3.0 * r;
        let truth = stretches(r, p, u, len);
        let (c, l) = (circle(0.0, 0.0, r), line(p, [u.x, u.y, u.z]));
        let label = format!("draw {draw}: r {r:e} u {u:?}; {}", fuzz::replay());
        // The circle from the planted end round, short of a turn.
        let span = (0.0, 0.999 * TAU);
        for (met, _) in both(&Span::new(&c, span), &Span::new(&l, (0.0, len))) {
            if let Ok(met) = met {
                assert!(
                    met.points.len() >= truth,
                    "{label}: {} read, the grid has {truth}",
                    met.points.len()
                );
                two += usize::from(met.points.len() >= 2);
            }
        }
        let k = Interval::from_f64;
        let (c, l) = (
            circle(k(0.0), k(0.0), k(r)),
            line(Point3::new(k(r), k(0.0), k(0.0)), [u.x, u.y, u.z]),
        );
        let on = Span::new(&c, (k(span.0), k(span.1)));
        if let Ok(met) = meet(&on, &Span::new(&l, (k(0.0), k(len))), band()) {
            assert!(met.points.len() >= truth, "{label}: at Interval");
        }
    }
    println!("{two} reads found two");
}

/// Whether `meet` lists a meeting of two spans that cross at `turn` at the
/// point `at`, within the run in which they stay in the zero about it, or
/// refuses, in either order, and answers in one at least.
fn lists(a: &Span<'_, f64>, b: &Span<'_, f64>, (at, turn): (Point3<f64>, f64), label: &str) {
    let run = 1.1 * band().zero() / turn.sin();
    let mut answers = 0;
    for met in [meet(a, b, band()), meet(b, a, band())] {
        let Ok(met) = met else { continue };
        answers += 1;
        let near = |m: &super::Meeting<f64>| (m.point - at).norm() < run;
        assert!(
            met.points.iter().any(near),
            "{label}: {at:?} goes unsaid: {:?}",
            met.points
        );
    }
    assert!(answers > 0, "{label}: refused in both orders");
}

/// **Two span ends at one root leave the other root owed.** An arc comes round
/// to a gap that a line through the gap's middle crosses within the zero of
/// both the arc's ends, and the line crosses the arc again. Red where two found
/// meetings are taken for both roots.
#[test]
fn two_ends_at_one_root_leave_the_other_crossing_owed() {
    let r = 0.5;
    let c = circle(0.0, 0.0, r);
    let o = Point3::new(r, 0.0, 0.0);
    for turn in [0.01_f64, 0.03, 0.05] {
        for gap in [22.0, 30.0, 40.0] {
            let half = 0.5 * gap * 1e-9 / r;
            let l = line(o, [-turn.sin(), turn.cos(), 0.0]);
            let again = l.eval(2.0 * r * turn.sin());
            let arc = Span::new(&c, (half, core::f64::consts::TAU - half));
            let own = Span::new(&l, (-0.2, 0.2));
            lists(
                &arc,
                &own,
                (again, turn),
                &format!("turn {turn}, gap {gap}"),
            );
        }
    }
}

/// **So does the line's end beside the arc's**: a line that starts a little
/// inside an arc runs back out through the arc's start and meets the arc again
/// past its gap. Red where two found meetings are taken for both roots.
#[test]
fn a_line_from_inside_an_arcs_start_meets_it_again_past_its_gap() {
    let (r, turn) = (3.854, 7.1e-4_f64);
    let c = circle(0.0, 0.0, r);
    let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), -turn.cos(), 0.0]);
    let again = l.eval(2.0 * r * turn.sin());
    let arc = Span::new(&c, (0.0, core::f64::consts::TAU - 9e-4 / r));
    for into in [12.0, 22.9, 200.0] {
        let own = Span::new(&l, (-into * 1e-9, 0.1));
        lists(&arc, &own, (again, turn), &format!("from {into} inside"));
    }
}

/// **And two circles in one plane**, through the middle of an arc's gap within
/// the zero of both its ends, outside each other and one inside the other. Red
/// where two found meetings are taken for both roots.
#[test]
fn two_circles_through_a_gap_leave_their_other_crossing_owed() {
    let r = 0.375;
    let c = circle(0.0, 0.0, r);
    let j = Point3::new(r, 0.0, 0.0);
    for (q, side) in [(1.5, 1.0), (0.5, -1.0)] {
        for (turn, gap) in [(7e-4_f64, 25.0), (7e-4, 1000.0), (0.01, 25.0)] {
            // The second's centre, `q` from the first's gap, turned about it.
            let to = v::<f64>([side * turn.cos(), side * turn.sin(), 0.0]);
            let at = j + to * q;
            let other = circle(at.x, at.y, q);
            // The gap's middle, reflected across the line of centres.
            let along = (at - Point3::origin()).normalize();
            let from = j - Point3::origin();
            let again = Point3::origin() + along * (2.0 * from.dot(along)) - from;
            let half = 0.5 * gap * 1e-9 / r;
            let arc = Span::new(&c, (half, core::f64::consts::TAU - half));
            let start = (j.y - at.y).atan2(j.x - at.x);
            let own = Span::new(&other, (start - 0.5, start + 0.5));
            let label = format!("radius {q}, turn {turn}, gap {gap}");
            lists(&arc, &own, (again, turn), &label);
        }
    }
}

/// **Over a box, a root whose side is left open is offered and never passed
/// over.** The arc and the line through its gap's middle, the line's turn from
/// the tangent boxed: from none, where it touches the arc between the two ends,
/// to where it crosses the arc again far off. The two ends lie either side of
/// the touch at the near member and on one side of the extreme at the far one.
/// A box of turns alike lists the crossing. Red where an open side is taken to
/// account for the other root, which answers the wide box with two, and where
/// the open side stays on the log beside the reading that decides past it.
#[test]
fn a_root_of_an_open_side_is_offered_over_a_box() {
    fn read<T: StoresFoot>(turn: T) -> [(Met<T>, Vec<geom_core::Predicate>); 2] {
        let f = T::from_f64;
        let r = 0.5;
        let c = circle(f(0.0), f(0.0), f(r));
        let dir = Vec3::new(T::zero() - turn.sin(), turn.cos(), T::zero());
        let o = Point3::new(f(r), T::zero(), T::zero());
        let l = Curve3::line(o, UnitVec3::squared(dir));
        let half = 15e-9 / r;
        let arc = Span::new(&c, (f(half), f(core::f64::consts::TAU - half)));
        both(&arc, &Span::new(&l, (f(-0.2), f(0.2))))
    }
    let told = |turn: f64, half: f64| over_a_box(turn, half, read);
    for (met, open) in told(5e-3, 5e-3 - 1e-12) {
        assert!(met.is_err(), "from a touch to a crossing: {met:?}");
        assert!(!open.is_empty(), "the refusal says what it left open");
        assert!(!open.contains(&EdgePairPose::RootSide.erased()), "{open:?}");
    }
    for (met, open) in told(0.03, 1e-8) {
        assert_eq!(met.unwrap().points.len(), 3, "crossings alike");
        assert!(open.is_empty(), "nothing left undecided: {open:?}");
    }
}

/// **Where the curves stay in the zero between the roots, nothing is owed**: a
/// line, and a circle on either side, touch an arc that nearly closes a little
/// way past its gap, `0.9 ε` off at both the gap's edges. The two ends are the
/// two meetings there, and the reflection of either across the touch is in the
/// stretch of the nearer. Red where it is offered: no certificate joins it to
/// the end, and the pair refuses.
#[test]
fn a_touch_beside_two_found_ends_leaves_nothing_owed() {
    let r = 0.375;
    let c = circle(0.0, 0.0, r);
    let j = Point3::new(r, 0.0, 0.0);
    let gap = 30e-9 / r;
    for (own, bend, (lo, hi)) in [
        (line(j, [0.0, 1.0, 0.0]), 1.0 / r, (-0.2, 0.2)),
        (
            circle(r + 1.5, 0.0, 1.5),
            1.0 / r + 1.0 / 1.5,
            (PI - 0.1, PI + 0.1),
        ),
        (circle(r - 1.5, 0.0, 1.5), 1.0 / r - 1.0 / 1.5, (-0.1, 0.1)),
    ] {
        let far = (1.8 * band().zero() / bend).sqrt();
        let own = Span::new(&own, (lo, hi));
        let from = -far / r;
        let arc = Span::new(&c, (from, from + TAU - gap));
        for met in [meet(&arc, &own, band()), meet(&own, &arc, band())] {
            let points = met.unwrap().points.len();
            assert_eq!(points, 2, "bend {bend}");
        }
    }
}

/// **A reflection past a span's end is not owed**: a line that crosses an arc
/// at the arc's start and stops a little inside it, short of where it would
/// cross again, in the arc's plane or leaning out of it, so that at that root it
/// is within the zero of the circle or in the band's gap. What the pair has about that root shows at the line's end. Red where the
/// reflection's window is read there, whatever its gap, which reaches the
/// line's end and refuses.
#[test]
fn a_reflection_past_a_lines_end_is_not_owed() {
    let r = 0.5;
    let c = circle(0.0, 0.0, r);
    for sag in [2.0, 5.0, 9.0] {
        let turn = (2.0 * sag * band().zero() / r).sqrt();
        let arc = Span::new(&c, (0.0, 1.0));
        // How far over the plane the line is at that root, in zeros.
        for over in [0.0, 0.4, 1.5] {
            let lean = 0.5 * over * band().zero() / (r * turn);
            let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), lean]);
            let own = Span::new(&l, (-2.0 * r * turn, 22e-9));
            assert_eq!(counts(&arc, &own), [Some(1); 2], "{sag} deep, {over} over");
        }
    }
}

/// **Two crossings with the band's gap between them refuse**: an arc whose two
/// ends lie at one root of a line, and the line's other root, the arc nowhere
/// farther from it between than `2 ε` to `9 ε`. The band leaves open whether
/// that is one meeting or two. Red where the other root goes unoffered, which
/// answers with the ends alone.
#[test]
fn two_roots_with_the_gap_between_them_refuse() {
    let r = 0.5;
    let c = circle(0.0, 0.0, r);
    let half = 15e-9 / r;
    let arc = Span::new(&c, (half, TAU - half));
    for sag in [2.0, 5.0, 9.0] {
        let turn = (2.0 * sag * band().zero() / r).sqrt();
        let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), 0.0]);
        let own = Span::new(&l, (-0.2, 0.2));
        for met in [meet(&arc, &own, band()), meet(&own, &arc, band())] {
            let fault = met.unwrap_err().fault;
            assert!(
                matches!(fault, super::MeetFault::Escalated(_)),
                "{sag}: {fault:?}"
            );
        }
    }
}

/// **Two found ends, one at each root, leave none owed**: an arc over a chord
/// far past the zero, that starts `0.8 ε` inside the line and stops `0.8 ε`
/// outside it. Red where a reflection is offered all the same: a shallow
/// crossing sets it thousands of `ε` from the arc's other end, and the pair
/// refuses.
#[test]
fn two_ends_at_two_roots_leave_none_owed() {
    let r = 0.5;
    let c = circle(0.0, 0.0, r);
    let sag = 100.0 * band().zero();
    let l = line(Point3::new(r - sag, 0.0, 0.0), [0.0, 1.0, 0.0]);
    let at = |out: f64| ((r - sag + out * band().zero()) / r).acos();
    let arc = Span::new(&c, (-at(0.8), at(-0.8)));
    let own = Span::new(&l, (-0.2, 0.2));
    for met in [meet(&arc, &own, band()), meet(&own, &arc, band())] {
        assert_eq!(met.unwrap().points.len(), 2);
    }
}

/// **A root past a span's end leaves what reaches the spans to that end**, with
/// nothing found: a line runs toward an arc and stops `0.3 K·ε` and `0.6 K·ε`
/// short of it, its crossing with the circle past its stop. The pair is near on the
/// spans, and no root on them says so. The line's end reads in the band's gap,
/// and the pair refuses, in either order. Red where that end is let read clear,
/// which answers the pair apart.
#[test]
fn a_root_past_an_end_leaves_the_near_miss_to_the_end() {
    let r = 0.5;
    let c = circle(0.0, 0.0, r);
    let arc = Span::new(&c, (-1.0, 1.0));
    let ratio = band().escalate() / band().zero();
    for turn in [1e-3_f64, 0.05] {
        let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), 0.0]);
        for off in [0.3 * ratio, 0.6 * ratio] {
            let own = Span::new(&l, (-0.1, -off * band().zero() / turn));
            for met in [meet(&arc, &own, band()), meet(&own, &arc, band())] {
                let refused = met.unwrap_err();
                assert!(refused.found.is_empty(), "{:?}", refused.found);
                let fault = refused.fault;
                let held = matches!(fault, super::MeetFault::Escalated(_));
                assert!(held, "turn {turn}, {off} ε short: {fault:?}");
            }
        }
    }
}

/// **An end just past the escalation answers for itself**: a short line in an
/// arc's plane crosses its circle where the arc starts, and stops `25 ε` before
/// that, `2.5 ε` off the circle. It comes from `1.002` of the escalation off it.
/// So the line and the arc are apart. In the plane the walk to the root comes no
/// farther off than the escalation. Red where the way out is bounded by the
/// greater of the two bounds that hold there: that end is then undecided, and the
/// pair refuses.
#[test]
fn an_end_just_past_the_escalation_is_not_on_the_way_out() {
    let (r, turn) = (0.5, 0.1_f64);
    let c = circle(0.0, 0.0, r);
    let arc = Span::new(&c, (0.0, 1.0));
    let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), 0.0]);
    let own = Span::new(&l, (-1.002 * E / turn.sin(), -25.0 * Z));
    assert_eq!(counts(&arc, &own), [Some(0); 2]);
}

/// How many meetings each order lists, `None` where it refuses.
fn counts(a: &Span<'_, f64>, b: &Span<'_, f64>) -> [Option<usize>; 2] {
    [meet(a, b, band()), meet(b, a, band())].map(|m| m.ok().map(|m| m.points.len()))
}

/// **Nor is a reflection past the arc's end**: a line crosses an arc at the
/// arc's stop, or `22 nm` before it, and would cross the circle again past it.
/// Red where only the line's end is asked: the reflection's window reaches the
/// arc's stop, and the pair refuses.
#[test]
fn a_reflection_past_an_arcs_end_is_not_owed() {
    let r = 0.5;
    let c = circle(0.0, 0.0, r);
    for sag in [2.0, 5.0, 9.0] {
        let turn = (2.0 * sag * Z / r).sqrt();
        let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), 0.0]);
        let own = Span::new(&l, (-0.2, 0.2));
        for stop in [0.0, 22e-9 / r] {
            let arc = Span::new(&c, (-1.0, stop));
            assert_eq!(counts(&arc, &own), [Some(1); 2], "{sag} deep, to {stop:e}");
        }
    }
}

/// **A near miss short of a line's end is not passed over** where the end reads
/// clear, at a band whose escalation is `2.335` zeros: the line leans, passes
/// the arc `2.31 ε` off just short of its own end, and ends `2.37 ε` off. That
/// near miss is on a stretch that no end reads, so the pair refuses. Red where a
/// reflection past an end is dropped without asking how each end reads.
#[test]
fn a_near_miss_short_of_a_lines_end_is_not_passed_over() {
    let band = Band::new(Z, 2.335 * Z).unwrap();
    let (r, sag) = (0.5, 2.42 * Z);
    let turn = (2.0 * sag / r).sqrt();
    let chord = 2.0 * r * turn.sin();
    let c = circle(0.0, 0.0, r);
    let l = line(
        Point3::new(r, 0.0, 0.38 * Z),
        [-turn.sin(), turn.cos(), 1.99 * Z / chord],
    );
    let (arc, own) = (
        Span::new(&c, (-0.5, 0.5)),
        Span::new(&l, (0.0, chord - 6e-9)),
    );
    for met in [meet(&arc, &own, band), meet(&own, &arc, band)] {
        let fault = met.unwrap_err().fault;
        assert!(matches!(fault, super::MeetFault::Escalated(_)), "{fault:?}");
    }
}

/// **A line that touches at the residual's crest leaves nothing owed**, as one
/// that touches at its trough does: turned end for end, its normal in the plane
/// turns too, and the touch is at the other extreme. Red where either extreme
/// alone is asked: the reflection is offered, and the pair refuses.
#[test]
fn a_line_touching_at_either_extreme_leaves_nothing_owed() {
    let r = 0.375;
    let c = circle(0.0, 0.0, r);
    let from = -(1.8 * Z * r).sqrt() / r;
    let arc = Span::new(&c, (from, from + TAU - 30.0 * Z / r));
    for dir in [1.0, -1.0] {
        let l = line(Point3::new(r, 0.0, 0.0), [0.0, dir, 0.0]);
        let own = Span::new(&l, (-0.2, 0.2));
        assert_eq!(counts(&arc, &own), [Some(2); 2], "toward {dir}");
    }
}

/// **Two circles' touch is read at the touch**: a circle leans about the
/// tangent it shares with another, so they part by nothing there and by
/// `1.6 ε` across. Red where the touch takes the most that one lies over the
/// other's plane: the reflection is offered, and the pair refuses.
#[test]
fn a_leaning_circles_touch_beside_two_found_ends_leaves_nothing_owed() {
    let (r, q) = (0.25, 1.5);
    let lean = 0.8 * Z / r;
    let c = Curve3::Circle(Circle::new(
        Frame::new(
            Point3::new(r - r * lean.cos(), 0.0, -r * lean.sin()),
            v([-lean.sin(), 0.0, lean.cos()]),
            v([lean.cos(), 0.0, lean.sin()]),
        ),
        Size::fixture(r),
    ));
    for (cx, mid, bend) in [
        (r + q, PI, 1.0 / r + 1.0 / q),
        (r - q, 0.0, 1.0 / r - 1.0 / q),
    ] {
        let other = circle(cx, 0.0, q);
        let own = Span::new(&other, (mid - 0.1, mid + 0.1));
        let from = -(1.6 * Z / bend).sqrt() / r;
        let arc = Span::new(&c, (from, from + TAU - 30.0 * Z / r));
        assert_eq!(counts(&arc, &own), [Some(2); 2], "bend {bend}");
    }
}

/// **And counts how far one lies over the other there.** A circle holds a
/// smaller one but for a sliver `0.9 ε` deep, and lies `0.9 ε` over its plane,
/// so between their two crossings they are `1.27 ε` apart: in the band's gap,
/// and one meeting or two is undecided. The small circle's arc comes round to a
/// gap at one crossing. Red where the touch is read in the plane alone, which
/// answers with the arc's ends.
#[test]
fn two_circles_touch_counts_the_height_of_one_over_the_other() {
    let (r, q) = (0.5, 1.5);
    let c = circle(0.0, 0.0, r);
    let d = q - r + 0.9 * Z;
    let at = ((q * q - r * r - d * d) / (2.0 * r * d)).acos();
    let half = 15.0 * Z / r;
    let arc = Span::new(&c, (at + half, at + TAU - half));
    let over = |up: f64| {
        let frame = Frame::new(
            Point3::new(-d, 0.0, up),
            v([0.0, 0.0, 1.0]),
            v([1.0, 0.0, 0.0]),
        );
        Curve3::Circle(Circle::new(frame, Size::fixture(q)))
    };
    let own = |c: &Curve3<f64>| counts(&arc, &Span::new(c, (-0.5, 0.5)));
    assert_eq!(own(&over(0.9 * Z)), [None; 2], "over the plane");
    let flat = own(&over(0.0));
    assert!(flat.iter().all(Option::is_some), "in it: {flat:?}");
}

/// **So does a line's**: a line cuts a sliver `0.6 ε` deep off a circle and lies
/// `0.9 ε` over its plane, so between their two crossings they are `1.08 ε`
/// apart. The circle's arc comes round to a gap at one crossing. Red where the
/// line's touch is read in the plane alone, which answers with the arc's ends.
#[test]
fn a_lines_touch_counts_its_height_over_the_plane() {
    let (r, sag) = (0.5, 0.6 * Z);
    let c = circle(0.0, 0.0, r);
    let (at, half) = (((r - sag) / r).acos(), 15.0 * Z / r);
    let arc = Span::new(&c, (at + half, at + TAU - half));
    let over = |up: f64| {
        let l = line(Point3::new(r - sag, 0.0, up), [0.0, 1.0, 0.0]);
        counts(&arc, &Span::new(&l, (-0.2, 0.2)))
    };
    assert_eq!(over(0.9 * Z), [None; 2], "over the plane");
    let flat = over(0.0);
    assert!(flat.iter().all(Option::is_some), "in it: {flat:?}");
}

/// **Three found ends, two at one root and the third at the other, leave none
/// owed.** Red where the first is compared with the second alone: the line's end
/// stands `ε/sin` from its root, and the reflection lands beside it.
#[test]
fn three_ends_at_two_roots_leave_none_owed() {
    let (r, turn) = (0.5, 3e-3_f64);
    let c = circle(0.0, 0.0, r);
    let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), 0.0]);
    let half = 15.0 * Z / r;
    let gapped = Span::new(&c, (half, TAU - half));
    let ends = Span::new(&l, (-0.2, 2.0 * r * turn.sin() + 0.8 * Z / turn));
    assert_eq!(counts(&gapped, &ends), [Some(3); 2]);
}

/// **A line in a thin ellipse's own plane, from its tip, that stops short of the
/// ellipse's side is one meeting.** The tip is `8 ε` round, tighter than the
/// band, so no bound on the bend holds the way out to the root past the line's
/// end; in the plane there is no height to turn on it. Red where the bend is
/// asked for whatever the lean: the root is read through its window, and the
/// pair refuses.
#[test]
fn a_line_from_a_thin_ellipses_tip_in_its_plane_is_one_meeting() {
    let (a, b) = (2.645e-4, 1.4674e-6);
    let c = ellipse(a, b);
    let arc = Span::new(&c, (-0.0455, 0.047));
    let turn = 0.233_f64;
    let l = line(Point3::new(a, 0.0, 0.0), [-turn.cos(), turn.sin(), 0.0]);
    for long in [35e-9, 37.5e-9, 40e-9] {
        let own = Span::new(&l, (0.0, long));
        assert_eq!(counts(&arc, &own), [Some(1); 2], "{long:e} long");
    }
}

/// **Leaning, the same line asks its whole turn**: its height over the plane
/// swings `0.45` or `0.6` zeros either way round the ellipse. At `0.45` the whole
/// turn is `0.9` zeros, and the pair is one meeting. At `0.6` it is `1.2`, no bound
/// holds at that tip, and the pair refuses
/// (`work/cpair/a-line-leaning-over-a-tip-tighter-than-the-band-refuses-for-a-root-past-an-end.md`).
/// Red where the turn is not asked against the zero, and where one swing is taken
/// for the whole of it.
#[test]
fn a_line_leaning_from_a_thin_ellipses_tip_asks_its_whole_turn() {
    let (a, b) = (2.645e-4, 1.4674e-6);
    let c = ellipse(a, b);
    let arc = Span::new(&c, (-0.0455, 0.047));
    let turn = 0.233_f64;
    let read = |swing: f64, long: f64| {
        let dir = [-turn.cos(), turn.sin(), swing * Z / a];
        let l = line(Point3::new(a, 0.0, 0.0), dir);
        counts(&arc, &Span::new(&l, (0.0, long)))
    };
    for long in [35e-9, 37.5e-9, 40e-9] {
        assert_eq!(read(0.45, long), [Some(1); 2], "{long:e} long");
        assert_eq!(read(0.6, long), [None; 2], "{long:e} long");
    }
}

/// **Nor is a near miss short of an arc's end passed over**, the mirror of
/// `a_near_miss_short_of_a_lines_end_is_not_passed_over`: the line runs on, and
/// the arc stops `2.37 ε` off. Red where the line's ends alone are asked how
/// they read.
#[test]
fn a_near_miss_short_of_an_arcs_end_is_not_passed_over() {
    let band = Band::new(Z, 2.335 * Z).unwrap();
    let (r, sag) = (0.5, 2.42 * Z);
    let turn = (2.0 * sag / r).sqrt();
    let chord = 2.0 * r * turn.sin();
    let c = circle(0.0, 0.0, r);
    let l = line(
        Point3::new(r, 0.0, 0.38 * Z),
        [-turn.sin(), turn.cos(), 1.99 * Z / chord],
    );
    let arc = Span::new(&c, (0.0, 2.0 * turn - 6.0 * Z / r));
    let own = Span::new(&l, (-3e-5, chord + 3e-5));
    for met in [meet(&arc, &own, band), meet(&own, &arc, band)] {
        let fault = met.unwrap_err().fault;
        assert!(matches!(fault, super::MeetFault::Escalated(_)), "{fault:?}");
    }
}

/// A runner across an arc that comes round to a gap, both ends of each near
/// the runner's two crossings of the circle: `at` the circle's radius, the
/// runner's turn off the tangent at the first crossing, how far off it the
/// arc's start and its stop lie, the runner's two ends, and the radius of a
/// runner that is a circle (`round`). The quantity `which` is `p`.
fn run_past_a_gap<T: StoresFoot>(
    p: T,
    which: usize,
    at: [f64; 7],
    round: bool,
) -> [(Option<usize>, Recorded); 2] {
    let k = T::from_f64;
    let [r, turn, start, stop, from, to, q] =
        core::array::from_fn(|i| if i == which { p } else { k(at[i]) });
    let (s, c) = (turn.sin(), turn.cos());
    let zero = T::zero();
    let arc = circle(zero, zero, r);
    let (runner, run) = if round {
        let centre = Point3::new(r - q * c, zero - q * s, zero);
        let frame = Frame::new(centre, v([0.0, 0.0, 1.0]), Vec3::new(c, s, zero));
        let runner = Curve3::Circle(Circle::new(frame, Size::fixture(q)));
        (runner, (from / q, to / q))
    } else {
        let along = UnitVec3::squared(Vec3::new(zero - s, c, zero));
        (Curve3::line(Point3::new(r, zero, zero), along), (from, to))
    };
    let a = Span::new(&arc, (start / r, k(TAU) + stop / r));
    let b = Span::new(&runner, run);
    [(&a, &b), (&b, &a)].map(|(a, b)| {
        let bracket = Bracket::open();
        let met = meet(a, b, band());
        (met.ok().map(|m| m.points.len()), bracket.finish())
    })
}

/// **A box that takes another road than its middle leaves the middle's
/// record**: four boxes that read the found meetings, or a root past an end, by
/// another road than their middle does, and one that certifies an end's run in
/// more pieces. Red where the route is on the record: each box answers as its
/// middle, with nothing undecided, by other readings.
#[test]
fn a_box_that_takes_another_road_leaves_its_middles_record() {
    type Pose = (&'static str, [f64; 3], [f64; 3], Option<f64>, (usize, f64));
    let poses: [Pose; 5] = [
        (
            "a touch, and the ends for each root",
            [
                2.2300487332143284,
                2.726046756992031e-5,
                -9.252366186469548e-6,
            ],
            [-9.321220880530623e-6, -0.04, -3.56090416506704e-9],
            None,
            (1, 2.4369997899869845e-6),
        ),
        (
            "a touch, and the other root solved for",
            [
                1.652729273387806,
                1.902638371532589e-5,
                -6.619410404479874e-7,
            ],
            [-2.316793641567956e-6, 2.534059227958117e-6, 0.05],
            None,
            (1, 5.001311587104246e-6),
        ),
        (
            "a touch, and a meeting on either side",
            [
                0.16546846816789057,
                4.0919364985213296e-5,
                -5.992032869334247e-9,
            ],
            [-1.356815284338603e-5, -0.04, 0.05],
            Some(0.04967954195496228),
            (0, 5.940618130687994e-5),
        ),
        (
            "the ends for a root, and its stretch off the span",
            [
                1.4809037062722195,
                0.19651188495420824,
                1.4985282466957077e-6,
            ],
            [
                -1.8324684221694407e-7,
                -3.3249186204507867e-9,
                0.5782915471834481,
            ],
            None,
            (4, 5.506794330238929e-8),
        ),
        (
            "an end's run in more pieces",
            [
                0.29817650358133124,
                0.0034855177676298703,
                1.7940585105001875e-9,
            ],
            [-8.995847564065162e-6, -0.04, 0.05],
            None,
            (1, 4.7238e-6),
        ),
    ];
    for (label, [r, turn, start], [stop, from, to], q, (which, half)) in poses {
        let at = [r, turn, start, stop, from, to, q.unwrap_or(1.0)];
        let round = q.is_some();
        let middle = run_past_a_gap(at[which], which, at, round);
        let boxed = over_a_box(at[which], half, |p| run_past_a_gap(p, which, at, round));
        for ((met, left), (own, member)) in boxed.into_iter().zip(middle) {
            assert!(own.is_some() && member.escalations.is_empty(), "{label}");
            assert_eq!(met, own, "{label}");
            assert!(left.escalations.is_empty(), "{label}: {left:?}");
            assert_eq!(left.verdicts, member.verdicts, "{label}: two records");
        }
    }
}

/// **A box answers only where each of its members does**: a line that ends on
/// an ellipse's lowest point, leaning by a hundredth in the ellipse's plane and
/// a ten-thousandth out of it, its height boxed. Boxed to the zero, a member
/// crosses the ellipse again tens of zeros from that end, and leaves the
/// stretch between undecided; the box's own polish lands on the end, in the
/// ring of the meeting found there. Boxed far narrower, every member's
/// crossing is in that ring, and the box answers. Red where the ring is asked
/// about the place that the box's polish lands on alone: the wide box answers
/// with the end and leaves nothing open. Red too where a point scalar's pair is
/// charged for lying elsewhere: a line that ends short of the crossing refuses.
#[test]
fn a_ring_is_open_where_a_members_pair_may_leave_it() {
    fn read<T: StoresFoot>(p: T, flip: bool) -> (Option<usize>, usize) {
        let k = T::from_f64;
        let round = ellipse(1.0, 0.5);
        let lean = UnitVec3::squared(Vec3::new(k(1.0), k(0.01), k(1e-4)));
        let own = Curve3::line(Point3::new(k(0.0), k(-0.5) + p, k(0.0)), lean);
        let (round, own) = (
            Span::new(&round, (k(-2.5), k(-0.5))),
            Span::new(&own, (k(-1.0), k(0.0))),
        );
        let bracket = Bracket::open();
        let met = if flip {
            meet(&own, &round, band())
        } else {
            meet(&round, &own, band())
        };
        let met = met.ok().map(|m| m.points.len());
        (met, bracket.finish().escalations.len())
    }
    for flip in [false, true] {
        for (half, answers) in [(0.8 * Z, false), (0.005 * Z, true)] {
            let members = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|x| read(x * half, flip));
            let all = members.iter().all(|&m| m == (Some(1), 0));
            for (x, &m) in [-1.0, -0.5, 0.0, 0.5, 1.0].iter().zip(&members) {
                let dual = read(geom_core::Dual::<f64>::variable(x * half), flip);
                assert_eq!(dual, m, "a dual reads its value's own pair");
            }
            assert_eq!(members[0], (Some(1), 0), "a crossing past the line's end");
            assert_eq!(all, answers, "{half:e}: {members:?}");
            let (met, open) = over_a_box(0.0, half, |p| read(p, flip));
            assert_eq!(
                met.is_some() && open == 0,
                answers,
                "{half:e}: {met:?}, {open}"
            );
        }
    }
}

/// **A span centred in another of its curve is read over a box on its slide
/// as at the nominal**: a line's and a circle's, in both orders, with the
/// `f64` reading's decisions in its order and none left open. The two spans'
/// middles are one point at the nominal alone, and a run read by its length
/// asks nothing of either. Red where a run is shown by a span's middle and
/// both are read.
#[test]
fn a_span_centred_in_another_reads_its_run_over_a_box_on_its_slide() {
    type Record = Vec<(geom_core::Predicate, geom_core::Sign)>;
    fn read<T: geom::StoresFoot>(s: T, round: bool) -> [(Met<T>, Record, usize); 2] {
        let k = T::from_f64;
        let c = if round {
            circle(k(0.0), k(0.0), k(1.0))
        } else {
            line(Point3::origin(), [1.0, 0.0, 0.0])
        };
        let a = Span::new(&c, (k(0.0), k(1.0)));
        let b = Span::new(&c, (s - k(0.25), s + k(0.25)));
        [(&a, &b), (&b, &a)].map(|(a, b)| {
            let bracket = Bracket::open();
            let met = meet(a, b, band());
            let log = bracket.finish();
            let signs = log.verdicts.iter().map(|v| (v.predicate, v.sign));
            (met, signs.collect(), log.escalations.len())
        })
    }
    for round in [false, true] {
        let at_f64 = read(0.5, round);
        let boxed = over_a_box(0.5, 1e-6, |s| read(s, round));
        for ((_, want, _), (met, got, open)) in at_f64.iter().zip(&boxed) {
            assert!(
                met.as_ref().is_ok_and(Meetings::shares_a_run),
                "round {round}: {met:?}"
            );
            assert_eq!(*open, 0, "round {round}: nothing is left open");
            assert_eq!(got, want, "round {round}");
        }
    }
}

/// **A member's pair can leave the ring where the box's holds both its
/// points** (`Seat`): a line that ends on a flat ellipse
/// and leans on it by 2.4e-3, slid across by a twelfth of the zero. The box's own
/// pair is a gap of less than that from the meeting at the end, and the members
/// of its lower part refuse. Red where a box's pair is not charged for how far a
/// member's can lie.
#[test]
fn a_box_is_open_where_its_own_pair_is_in_the_ring_and_a_members_is_not() {
    fn read<T: StoresFoot>(p: T, flip: bool) -> (Option<usize>, usize) {
        let k = T::from_f64;
        let (major, minor) = (
            0.048964186422999406,
            0.048964186422999406 * 0.003033330841413024,
        );
        let (foot, turn, tilt) = (
            1.9886839961525633_f64,
            -0.0024354207688456427_f64,
            0.0006925895101925965_f64,
        );
        let round = ellipse(major, minor);
        let (tx, ty) = (-0.9999990928986955, -0.0013469230810255629);
        let ((s, c), (up, flat)) = (turn.sin_cos(), tilt.sin_cos());
        let lean = Vec3::new((tx * c - ty * s) * flat, (tx * s + ty * c) * flat, up);
        let at = Point3::new(k(major * foot.cos()), k(minor * foot.sin()) + p, k(0.0));
        let own = Curve3::line(
            at,
            UnitVec3::squared(Vec3::new(k(lean.x), k(lean.y), k(lean.z))),
        );
        let round = Span::new(&round, (k(1.0946250749269288), k(3.0485954451665656)));
        let own = Span::new(&own, (k(-6.47658845371482e-10), k(0.0388670688213117)));
        let bracket = Bracket::open();
        let met = if flip {
            meet(&own, &round, band())
        } else {
            meet(&round, &own, band())
        };
        let met = met.ok().map(|m| m.points.len());
        (met, bracket.finish().escalations.len())
    }
    let half = 0.08 * Z;
    for flip in [false, true] {
        assert_eq!(read(-half, flip).0, None, "the lower members refuse");
        assert_eq!(read(half, flip).0, Some(1), "the upper ones answer");
        let (met, open) = over_a_box(0.0, half, |p| read(p, flip));
        assert!(met.is_none() || open > 0, "flip {flip}: {met:?} in silence");
    }
}

/// **Which scalars hold one member** ([`super::one_member`]).
#[test]
fn a_box_is_not_one_member_at_any_scalar_that_holds_one() {
    use super::one_member;
    assert!(one_member::<f64>() && one_member::<geom_core::Dual<f64>>());
    assert!(one_member::<geom_core::Sym<f64>>());
    assert!(!one_member::<geom_core::Interval>() && !one_member::<Boxed>());
    assert!(!one_member::<geom_core::Dual<geom_core::Interval>>());
}

/// **A box says open what its own pair's place answers and a member's may not**
/// ([`super::first_unanswered`]): a refusal on a meter, which leaves no reading
/// of its own on the log, held at a pair in a found meeting's ring. Where a
/// member's pair can lie a metre off, something is left open. Red where a held
/// refusal is asked about the box's own pair alone.
#[test]
fn a_held_refusal_is_said_open_where_a_members_pair_may_leave_the_ring() {
    let open = |members: f64| {
        over_a_box(0.0, 1e-3, |_| {
            let points = found_at_the_origin().points;
            let seat = super::Seat {
                point: Point3::origin(),
                pair: Some((Point3::origin(), Boxed::from_f64(members))),
            };
            let meter = super::MeetFault::Unsettled(crate::roots::Unsettled::Meter {
                row: super::MeetRead::Window.erased(),
            });
            let bracket = Bracket::open();
            let fault = super::first_unanswered(&[(seat, meter)], &points, band());
            assert!(fault.is_none(), "the box's own pair is there: {fault:?}");
            bracket.finish().escalations.len()
        })
    };
    assert_eq!([open(0.0), open(1.0)], [0, 1]);
}

/// A line that ends on an ellipse, one of its numbers and one of the
/// ellipse's moved.
struct EndsOn {
    line: ([f64; 3], [f64; 3], (f64, f64)),
    ellipse: ([f64; 3], [f64; 2], f64, (f64, f64)),
}

impl EndsOn {
    /// The line met with the ellipse, its centre's `x` and its first axis
    /// `moved`: how many meetings where it answers, and the escalations left.
    fn read<T: StoresFoot>(&self, moved: [T; 2]) -> (Option<usize>, usize) {
        let k = T::from_f64;
        let (origin, dir, on_line) = self.line;
        let ([x, y, z], [major, minor], turn, on_ellipse) = self.ellipse;
        let own = line(Point3::from_array(origin.map(k)), dir);
        let at = Frame::new(
            Point3::new(k(x) + moved[0], k(y), k(z)),
            v([0.0, 0.0, 1.0]),
            v([turn.cos(), turn.sin(), 0.0]),
        );
        let sizes = [k(major) + moved[1], k(minor)].map(Size::fixture);
        let round = Curve3::Ellipse(Ellipse::new(at, sizes[0], sizes[1]));
        let (own, round) = (
            Span::new(&own, (k(on_line.0), k(on_line.1))),
            Span::new(&round, (k(on_ellipse.0), k(on_ellipse.1))),
        );
        let bracket = Bracket::open();
        let met = meet(&own, &round, band()).ok().map(|m| m.points.len());
        (met, bracket.finish().escalations.len())
    }

    /// That the box of `half` about the pose is left open, where its member at
    /// `-half` refuses.
    fn holds(&self, which: usize, half: f64) {
        fn at<T: Real>(which: usize, p: T) -> [T; 2] {
            core::array::from_fn(|k| if k == which { p } else { T::zero() })
        }
        assert_eq!(self.read(at(which, 0.0)), (Some(1), 0), "the middle");
        let member = self.read(at(which, -half));
        assert_eq!(member.0, None, "a member refuses: {member:?}");
        let wide = self.read(at(which, Interval::from_bounds(-half, half)));
        let leaf = over_a_box(0.0, half, |p| self.read(at(which, p)));
        let answers = [("a box", wide), ("a leaf's box", leaf)]
            .into_iter()
            .filter(|(_, read)| *read == (Some(1), 0));
        let answers: Vec<_> = answers.map(|(over, _)| over).collect();
        assert!(answers.is_empty(), "the end alone, over {answers:?}");
    }
}

/// **A box's pair with both points in a found meeting's ring answers only
/// where every member's is there** ([`super::Found::answers_for`]): the
/// ellipse's centre boxed to a third of the zero, whose own polish lands both
/// points at the line's end, while a member crosses past the ring. Red where
/// the ring is asked about both points of the box's own pair and no farther,
/// which [`a_ring_is_open_where_a_members_pair_may_leave_it`] is not.
#[test]
fn a_ring_is_asked_past_both_points_of_a_boxs_pair() {
    let pose = EndsOn {
        line: (
            [
                -0.297_887_736_563_792_97,
                0.557_902_108_348_149_5,
                0.000_148_853_039_919_824_72,
            ],
            [
                -0.471_006_656_215_840_87,
                0.882_129_655_889_865_6,
                0.000_235_359_714_397_592_93,
            ],
            (-0.632_449_101_584_001, 0.267_550_898_415_999),
        ),
        ellipse: (
            [-0.804_252_673_007_743_5, -0.044_244_607_304_377_46, 0.0],
            [2.209_991_667_392_073_6, 0.722_416_811_923_210_2],
            2.112_737_598_037_905,
            (-2.542_190_920_782_199_5, -0.842_190_920_782_199_7),
        ),
    };
    pose.holds(0, 3.154_664_961_471_219e-10);
}

/// **A box joins no two ends that a member keeps apart**: an ellipse's stop on
/// a line, 34 zeros past the line's own start, the ellipse's first axis boxed
/// to a ten-thousandth past where the `f64` run between them stops proving
/// ([`super::joined_to_ends`]). The box proves the run and answers one
/// meeting; the member at its end does not, and refuses.
#[test]
fn a_box_joins_no_ends_that_a_member_keeps_apart() {
    let pose = EndsOn {
        line: (
            [0.137_229_352_378_272_94, -0.746_649_370_581_941_9, 0.0],
            [0.932_754_560_370_286_3, -0.360_512_038_784_329_7, 0.0],
            (0.594_119_412_594_766_5, 1.494_119_446_501_673_4),
        ),
        ellipse: (
            [1.305_382_041_177_541_4, -0.084_833_464_467_998_33, 0.0],
            [1.134_869_080_252_843_4, 0.885_301_739_823_648_7],
            -2.639_529_157_002_147_3,
            (-0.337_110_493_470_289_2, 0.562_889_506_529_710_8),
        ),
    };
    pose.holds(1, 5.475_157_193_601_132_5e-11);
}
