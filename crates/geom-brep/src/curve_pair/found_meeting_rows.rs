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
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, MarginDiag, ParamSymbol, Point3, Real, Sign, Size, Sym, SymBudget, SymRules,
    UnitVec3, Vec3,
};
use test_utils::fuzz::{self, Rng};

use super::pose::EdgePairPose;
use super::{
    Candidate, Found, Hit, MeetRefusal, Meeting, Meetings, Ring, Span, WindowBound, WindowSpans,
    meet, posed, ring,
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
        let met = meet(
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
            assert!(matches!(ring, Ring::In), "{ring:?}");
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
    let _ = meet(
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

/// **Beside the crossing's threshold the box's record parts from its
/// member's**, pinned as it stands: the member answers by
/// `EdgePairPose::FoundOne`, the box straddles the row and solves, and
/// both read the one meeting with nothing undecided. An answering reading
/// that a box cannot take is
/// `work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`'s.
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
    let what = "two records of one crossing";
    test_utils::pinned_red::row(1e-9, &[1e-9], what, &["one record"], || {
        assert_eq!(boxed.1, member.1, "one record");
    });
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

/// What a near-closed arc is read against: a line, or a circle of this
/// radius whose centre lies on the arc's own side of their crossing
/// (positive) or on the other (negative).
#[derive(Clone, Copy, Debug)]
enum Beside {
    Line,
    Circle(f64),
}

/// **An arc come round near its start, and a curve through its gap.** The
/// arc is of the circle of radius `r` about the origin, or of the ellipse
/// whose other semi-axis is `across`, and runs from `at + gap.1` round to
/// `at − gap.0` (radians). The other curve starts its parameter at the
/// arc's point at `at`, `off` metres outside it, `turn` in from the tangent
/// there, and spans `run`, in metres. It stands `lift.0` over the arc's
/// plane there, and a line climbs `lift.1` for each metre along it.
#[derive(Clone, Copy, Debug)]
struct Narrow {
    r: f64,
    across: Option<f64>,
    at: f64,
    gap: (f64, f64),
    beside: Beside,
    off: f64,
    turn: f64,
    run: (f64, f64),
    lift: (f64, f64),
}

impl Narrow {
    /// Through the middle of a gap `gap` metres wide on a circle, running
    /// far to either side.
    fn through(r: f64, gap: f64, beside: Beside, turn: f64) -> Self {
        let half = 0.5 * gap / r;
        Self {
            r,
            across: None,
            at: 0.0,
            gap: (half, half),
            beside,
            off: 0.0,
            turn,
            run: (-0.2, 0.2),
            lift: (0.0, 0.0),
        }
    }

    fn semi_axes(&self) -> [f64; 2] {
        [self.r, self.across.unwrap_or(self.r)]
    }

    /// The arc's point at `t`.
    fn arc_at(&self, t: f64) -> [f64; 2] {
        let [a, b] = self.semi_axes();
        [a * t.cos(), b * t.sin()]
    }

    /// The other curve's first point and unit direction there.
    fn start(&self) -> ([f64; 2], [f64; 2]) {
        let [a, b] = self.semi_axes();
        let (s, c) = self.at.sin_cos();
        let speed = (a * s).hypot(b * c);
        let (tx, ty) = (-a * s / speed, b * c / speed);
        let (sin, cos) = self.turn.sin_cos();
        let [x, y] = self.arc_at(self.at);
        // Inward is the tangent's left.
        (
            [x + self.off * ty, y - self.off * tx],
            [tx * cos - ty * sin, ty * cos + tx * sin],
        )
    }

    /// The other circle's centre and signed radius.
    fn centre(&self, q: f64) -> [f64; 2] {
        let ([x, y], [ux, uy]) = self.start();
        [x - q * uy, y + q * ux]
    }

    /// How far `[x, y]` lies from the other curve, signed.
    fn from_other(&self, [x, y]: [f64; 2]) -> f64 {
        match self.beside {
            Beside::Line => {
                let ([px, py], [ux, uy]) = self.start();
                ux * (y - py) - uy * (x - px)
            }
            Beside::Circle(q) => {
                let [cx, cy] = self.centre(q);
                (x - cx).hypot(y - cy) - q.abs()
            }
        }
    }

    /// The metres along the other curve at which `[x, y]` lies.
    fn along(&self, [x, y]: [f64; 2]) -> f64 {
        let ([px, py], [ux, uy]) = self.start();
        match self.beside {
            Beside::Line => ux * (x - px) + uy * (y - py),
            Beside::Circle(q) => {
                let [cx, cy] = self.centre(q);
                let (dx, dy) = (x - cx, y - cy);
                let turned = (ux * dx + uy * dy).atan2(q.signum() * (uy * dx - ux * dy));
                q.abs() * turned
            }
        }
    }

    /// How far the arc's point at `t` lies from the other curve.
    fn gap_at(&self, t: f64) -> f64 {
        let p = self.arc_at(t);
        self.from_other(p)
            .hypot(self.height_at(t) / 1.0_f64.hypot(self.lift.1))
    }

    /// How far the other curve stands over the arc's point at `t`.
    fn height_at(&self, t: f64) -> f64 {
        self.lift.0 + self.lift.1 * self.along(self.arc_at(t))
    }

    /// The arc's and the other curve's spans.
    fn spans<T: StoresFoot, R>(&self, read: impl FnOnce(&Span<'_, T>, &Span<'_, T>) -> R) -> R {
        let k = T::from_f64;
        let [a, b] = self.semi_axes();
        let arc = if self.across.is_some() {
            ellipse(a, b)
        } else {
            circle(k(0.0), k(0.0), k(a))
        };
        let (p, u) = self.start();
        let (other, speed) = match self.beside {
            // Its parameter is metres of the line itself, climb and all.
            Beside::Line => (
                line(
                    Point3::new(k(p[0]), k(p[1]), k(self.lift.0)),
                    [u[0], u[1], self.lift.1],
                ),
                1.0 / 1.0_f64.hypot(self.lift.1),
            ),
            Beside::Circle(q) => {
                let [x, y] = self.centre(q);
                let (z, from) = (
                    v([0.0, 0.0, q.signum()]),
                    v([q.signum() * u[1], -q.signum() * u[0], 0.0]),
                );
                let at = Frame::new(Point3::new(k(x), k(y), k(self.lift.0)), z, from);
                (
                    Curve3::Circle(Circle::new(at, Size::fixture(k(q.abs())))),
                    q.abs(),
                )
            }
        };
        let arc = Span::new(
            &arc,
            (k(self.at + self.gap.1), k(self.at + TAU - self.gap.0)),
        );
        let run = (k(self.run.0 / speed), k(self.run.1 / speed));
        read(&arc, &Span::new(&other, run))
    }

    /// The meetings at `T`, in both orders, each its point in `f64`.
    fn read<T: StoresFoot + geom_core::SpanLocate>(
        &self,
        band: Band,
    ) -> [Option<Vec<[f64; 2]>>; 2] {
        self.spans::<T, _>(|a, b| {
            [(a, b), (b, a)].map(|(a, b)| {
                let mid = geom_core::interval::middle_of::<T>;
                let met = meet(a, b, band).ok()?;
                Some(
                    met.points
                        .iter()
                        .map(|m| [mid(m.point.x), mid(m.point.y)])
                        .collect(),
                )
            })
        })
    }

    /// The angles at which the arc's carrier crosses the other curve, in
    /// closed form: the residual is a first harmonic in the arc's angle, but
    /// for an ellipse against a circle, which is not read here.
    fn crossings(&self) -> Vec<f64> {
        let [a, b] = self.semi_axes();
        // `c + x·cos θ + y·sin θ`.
        let (c, x, y) = match self.beside {
            Beside::Line => {
                let ([px, py], [ux, uy]) = self.start();
                (uy * px - ux * py, -uy * a, ux * b)
            }
            Beside::Circle(q) => {
                let [cx, cy] = self.centre(q);
                // `|C|² + r² − q²`, the two near squares' difference first.
                let c = cx * cx + cy * cy + (a - q.abs()) * (a + q.abs());
                (c, -2.0 * a * cx, -2.0 * a * cy)
            }
        };
        let swing = x.hypot(y);
        if swing <= c.abs() {
            return Vec::new();
        }
        let (crest, open) = (y.atan2(x), (-c / swing).acos());
        // Polished on the distance itself, which the squares round coarsely.
        let polish = |mut t: f64| {
            for _ in 0..4 {
                let h = 1e-6;
                let f = |t: f64| self.from_other(self.arc_at(t));
                let slope = (f(t + h) - f(t - h)) / (2.0 * h);
                let step = f(t) / slope;
                if step.abs() < 1e-3 {
                    t -= step;
                }
            }
            t
        };
        [crest + open, crest - open].map(polish).to_vec()
    }

    /// Whether `[x, y]` on the arc's carrier lies on both spans, but for
    /// `slack` metres past their ends.
    fn on_both(&self, t: f64, slack: f64) -> bool {
        let speed = {
            let [a, b] = self.semi_axes();
            (a * t.sin()).hypot(b * t.cos())
        };
        let (from, to) = (self.at + self.gap.1, self.at + TAU - self.gap.0);
        let up = (t - from).rem_euclid(TAU);
        let on_arc = up <= to - from || (up - (to - from)).min(TAU - up) * speed <= slack;
        let s = self.along(self.arc_at(t));
        on_arc && s >= self.run.0 - slack && s <= self.run.1 + slack
    }

    /// **The crossings on both spans that `met` does not say.** One is said
    /// by a meeting in its stretch: the arc between them lies on both spans
    /// and nowhere past the band's escalation off the other curve. A
    /// crossing in plan is one only where the heights are half the zero
    /// apart or less.
    fn unsaid(&self, met: &[[f64; 2]], band: Band) -> Vec<f64> {
        let e = band.escalate();
        let [a, b] = self.semi_axes();
        let says = |t: f64, &[x, y]: &[f64; 2]| {
            // The meeting's foot on the arc's carrier: it may stand up to the
            // zero off it, which a thin ellipse's own angle magnifies.
            let mut to = (y / b).atan2(x / a);
            for _ in 0..20 {
                let (s, c) = to.sin_cos();
                let (dx, dy) = (a * c - x, b * s - y);
                let slope = -a * s * dx + b * c * dy;
                to -= slope / (a * s).hypot(b * c).powi(2);
            }
            let turn = (to - t + PI).rem_euclid(TAU) - PI;
            (0..=64).all(|i| {
                let t = t + turn * f64::from(i) / 64.0;
                self.on_both(t, e) && self.gap_at(t) <= 1.01 * e
            })
        };
        self.crossings()
            .into_iter()
            .filter(|&t| self.on_both(t, 0.0) && self.height_at(t).abs() <= 0.5 * band.zero())
            .filter(|&t| !met.iter().any(|m| says(t, m)))
            .collect()
    }
}

/// The bands the narrow rows are read at.
const BANDS: [f64; 3] = [1e-6, 1e-9, 1e-12];

/// [`Narrow::read`] at both scalars, none leaving a crossing unsaid.
/// Whether every read of each scalar answered.
fn says_every_crossing(n: &Narrow, band: Band, label: &str) -> [bool; 2] {
    let lanes = [
        ("f64", n.read::<f64>(band)),
        ("Interval", n.read::<Interval>(band)),
    ];
    lanes.map(|(lane, reads)| {
        for (order, met) in reads.iter().enumerate() {
            let Some(met) = met else { continue };
            let unsaid = n.unsaid(met, band);
            assert!(
                unsaid.is_empty(),
                "{label}, {lane}, order {order}: {met:?} leaves the crossings at {unsaid:?} unsaid, of {n:?}"
            );
        }
        reads.iter().all(Option::is_some)
    })
}

/// [`says_every_crossing`] of a row that is read: at `f64` in both orders, and at
/// `Interval` too but at the tightest band, where a shallow root's enclosure
/// is as wide as the band and may refuse.
fn reads_every_crossing(n: &Narrow, band: Band, label: &str) {
    let [point, interval] = says_every_crossing(n, band, label);
    assert!(point, "{label}: refused at f64, {n:?}");
    assert!(
        interval || band.zero() < 1e-10,
        "{label}: refused at Interval, {n:?}"
    );
}

/// **Two ends at one root leave the other crossing owed**: an arc comes
/// round to a narrow gap, and a line or a circle through the gap's middle is
/// within the zero of both its ends and crosses the arc again. Red where two
/// found meetings are taken for the harmonic's two roots without being told
/// apart as roots.
#[test]
fn two_ends_at_one_root_leave_the_other_crossing_owed() {
    let besides = [
        Beside::Line,
        Beside::Circle(1.5),
        Beside::Circle(-0.4),
        Beside::Circle(0.2),
    ];
    let mut posed = 0;
    for z in BANDS {
        let band = Band::new(z, 10.0 * z).unwrap();
        for r in [0.375, 0.5] {
            for beside in besides {
                for turn in [7e-4, 0.01, 0.03, 0.05] {
                    for times in [22.0, 25.0, 30.0, 40.0, 100.0, 1000.0] {
                        // Within the zero of both ends, or no such pose.
                        if 0.5 * times * f64::sin(turn) > 0.9 {
                            continue;
                        }
                        let n = Narrow::through(r, times * z, beside, turn);
                        let label = format!("z {z:e}, gap {times} z, turn {turn}");
                        // Nor where the gap takes in both roots.
                        let [other] = n.unsaid(&[], band)[..] else {
                            continue;
                        };
                        // How far the two part between the roots: read where
                        // that is past the band, and else at most refused.
                        let bend = match beside {
                            Beside::Line => 1.0 / r,
                            Beside::Circle(q) => (1.0 / r - 1.0 / q).abs(),
                        };
                        if 0.5 * turn * turn / bend < 2.0 * band.escalate() {
                            says_every_crossing(&n, band, &label);
                            continue;
                        }
                        posed += 1;
                        reads_every_crossing(&n, band, &label);
                        // Solved for, and not the far end's reflection.
                        let [x, y] = n.arc_at(other);
                        let near = |p: &[f64; 2]| (p[0] - x).hypot(p[1] - y) < 10.0 * z;
                        for met in n.read::<f64>(band).into_iter().flatten() {
                            assert!(met.iter().any(near), "{label}: {met:?}, {n:?}");
                        }
                    }
                }
            }
        }
    }
    assert!(posed > 200, "{posed} posed");
}

/// **Two ends of a tangent run leave nothing owed**: a line `1e-6` off the
/// tangent at an arc's start runs back over it from 10 µm on, and both ends
/// are on one side of the residual's crest, which is within the zero. Red
/// where the crest's other side is solved for, past the arc's start, and
/// refuses.
#[test]
fn two_ends_of_a_tangent_run_leave_nothing_owed() {
    let n = Narrow {
        gap: (0.5, 2e-6),
        run: (-0.2, 1e-5),
        ..Narrow::through(0.5, 0.0, Beside::Line, 1e-6)
    };
    let counts = n.read::<f64>(band()).map(|m| m.map(|m| m.len()));
    assert_eq!(counts, [Some(1); 2], "{n:?}");
}

/// **Nor need both ends be the arc's**: a line that starts inside an arc
/// and runs out through its start, both ends at that root, crosses the arc
/// again past its gap. Red as the row above.
#[test]
fn a_line_that_starts_inside_the_arc_leaves_the_other_crossing_owed() {
    for z in BANDS {
        let band = Band::new(z, 10.0 * z).unwrap();
        for times in [12.0, 22.9, 200.0] {
            let n = Narrow {
                r: 3.854,
                across: None,
                at: 0.0,
                gap: (0.9e-3 / 3.854, 0.0),
                beside: Beside::Line,
                off: 0.0,
                turn: -7.1e-4,
                run: (-1.0, times * z),
                lift: (0.0, 0.0),
            };
            let label = format!("z {z:e}, {times} z inside");
            assert_eq!(n.unsaid(&[], band).len(), 2, "{label}: {n:?} is posed");
            reads_every_crossing(&n, band, &label);
        }
    }
}

/// A band and a narrow row beside it: the arc's gap, how far the other
/// curve passes from its point there, its turn off the tangent, where its
/// span ends and how it stands over the arc's plane, each drawn over decades about the band. `None` where the arc
/// closes, and is no span of two ends.
fn drawn(rng: &mut Rng) -> (f64, Option<Narrow>) {
    let z = BANDS[rng.below(3)];
    let signed = |rng: &mut Rng, x: f64| if rng.below(2) == 0 { x } else { -x };
    let r = rng.log_uniform(0.01, 10.0);
    let across = (rng.below(4) == 0).then(|| r * rng.log_uniform(0.01, 1.0));
    let beside = if across.is_some() || rng.below(2) == 0 {
        Beside::Line
    } else {
        let q = r * rng.log_uniform(0.05, 20.0);
        Beside::Circle(signed(rng, q))
    };
    let beside_is_line = matches!(beside, Beside::Line);
    let gap = |rng: &mut Rng| match rng.below(4) {
        0 => 0.0,
        _ => rng.log_uniform(0.1 * z, 1e5 * z).min(0.1 * r) / r,
    };
    let end = |rng: &mut Rng| match rng.below(3) {
        0 => rng.log_uniform(0.1 * z, 1e5 * z).min(0.1 * r),
        _ => r * rng.range(1e-3, 0.5),
    };
    let off = z * rng.range(0.0, 1.5);
    let turn = rng.log_uniform(1e-5, 1.0);
    let n = Narrow {
        r,
        across,
        at: rng.range(-PI, PI),
        gap: (gap(rng), gap(rng)),
        beside,
        off: if rng.below(2) == 0 {
            0.0
        } else {
            signed(rng, off)
        },
        turn: signed(rng, turn),
        run: (-end(rng), end(rng)),
        lift: match rng.below(3) {
            0 => {
                let climb = rng.log_uniform(0.1 * z / r, 1.0);
                let climbs = beside_is_line && rng.below(2) == 0;
                (z * rng.range(-0.8, 0.8), if climbs { climb } else { 0.0 })
            }
            _ => (0.0, 0.0),
        },
    };
    (z, ((n.gap.0 + n.gap.1) * r >= 0.1 * z).then_some(n))
}

/// **No near-closed arc leaves a crossing unsaid**: a counterexample search
/// against the closed form ([`drawn`]).
#[test]
fn a_near_closed_arc_leaves_no_crossing_unsaid() {
    let mut rng = fuzz::start("a_near_closed_arc_leaves_no_crossing_unsaid");
    let draws = fuzz::scaled(300);
    for draw in 0..draws {
        let (z, Some(n)) = drawn(&mut rng) else {
            continue;
        };
        let band = Band::new(z, 10.0 * z).unwrap();
        let label = format!("draw {draw}, z {z:e}; {}", fuzz::replay());
        says_every_crossing(&n, band, &label);
    }
}
