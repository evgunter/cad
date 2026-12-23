//! **A loop two arcs bound is as thin as the arcs' gap, and nothing else
//! reads its width.** Two arcs within ε of each other between two places
//! where they meet are an overlap, whether those are the loop's two
//! corners, a corner and a crossing, or a tangency; a gap in band
//! refuses as undecided; and past it the loop is real, however small its
//! area over its perimeter, and runs the way it was drawn.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Interval, Point2, Tol};
use profile::{
    ContactKind, EscalationSite, Profile, ProfileError, ProfileLoop, RawLoop, Segment, SegmentRef,
    SketchPlane, test_support::bulge_loop,
};
use test_utils::fuzz;

use crate::common;

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/validate.rs",
    "crates/profile/tests/common/",
];

fn eps() -> f64 {
    Tol::witness().eps()
}

fn sref(segment_index: usize) -> SegmentRef {
    SegmentRef {
        loop_index: 0,
        segment_index,
    }
}

/// A verdict as `f64` and `Interval` must share it: `Ok` with which of
/// the two authored segments the canonical loop leaves its first vertex
/// on, or the refusal.
#[derive(Clone, Debug, PartialEq)]
enum Read {
    /// The loop validates, and was reversed or not.
    Valid {
        reversed: bool,
    },
    Overlap,
    Crossing,
    Tangency,
    /// The arcs' pair escalated on this predicate.
    Undecided(&'static str),
    Other(String),
}

fn read(p: &Profile<f64>) -> Read {
    let at_f64 = verdict(p);
    let at_interval = verdict(&common::lift::<Interval>(p));
    assert_eq!(at_f64, at_interval, "f64 and Interval disagree");
    at_f64
}

fn verdict<T: geom_core::Decide>(p: &Profile<T>) -> Read {
    let pair = (sref(0), sref(1));
    match p.validate_recording(Tol::witness()) {
        Ok((_, structure)) => Read::Valid {
            reversed: structure.loops[0].reversed,
        },
        Err(ProfileError::NonSimple {
            first,
            second,
            kind,
        }) if (first, second) == pair => match kind {
            ContactKind::Overlap => Read::Overlap,
            ContactKind::Crossing => Read::Crossing,
            ContactKind::Touch => Read::Other("touch".to_owned()),
        },
        Err(ProfileError::TangentialContact { first, second }) if (first, second) == pair => {
            Read::Tangency
        }
        Err(ProfileError::Escalated {
            site: EscalationSite::SegmentPair(first, second),
            source,
            ..
        }) if (first, second) == pair => Read::Undecided(source.predicate.unwrap_or("none")),
        Err(e) => Read::Other(format!("{e}")),
    }
}

fn one_loop(lp: ProfileLoop<f64>) -> Profile<f64> {
    Profile::new(SketchPlane::xy(), vec![lp])
}

/// Two arcs over the chord from `p0` to `p1`, both bowing to its left:
/// out along the one of bulge `b`, and back along one that bows `gap`
/// further. Drawn that way the loop runs counterclockwise; `clockwise`
/// goes out along the further arc.
fn lens(p0: Point2<f64>, p1: Point2<f64>, b: f64, gap: f64, clockwise: bool) -> Profile<f64> {
    let far = b + 2.0 * gap / p0.distance(p1);
    let (out, back) = if clockwise { (far, b) } else { (b, far) };
    one_loop(bulge_loop(vec![(p0, -out), (p1, back)]))
}

fn unit_lens(gap: f64, clockwise: bool) -> Profile<f64> {
    let (p0, p1) = (Point2::new(0.0, 0.0), Point2::new(1.0, 0.0));
    lens(p0, p1, 0.05, gap, clockwise)
}

/// **Two arcs over one chord**, by their gap at its widest: within ε an
/// overlap, in band undecided at the pair, and past the band a loop. The
/// rows past it are 7 to 10ε wide by area over perimeter, and each runs
/// the way it was drawn.
#[test]
fn two_arcs_over_one_chord_are_a_loop_by_their_gap() {
    for (gap, refuses) in [
        (0.05, Some(Read::Overlap)),
        (0.3, Some(Read::Overlap)),
        (0.98, Some(Read::Overlap)),
        (1.02, Some(Read::Undecided("carrier_circles_internal"))),
        (5.0, Some(Read::Undecided("carrier_circles_internal"))),
        (9.8, Some(Read::Undecided("carrier_circles_internal"))),
        (10.2, None),
        (12.0, None),
        (14.5, None),
        (1000.0, None),
    ] {
        for clockwise in [false, true] {
            let got = read(&unit_lens(gap * eps(), clockwise));
            let want = refuses.clone().unwrap_or(Read::Valid {
                reversed: clockwise,
            });
            assert_eq!(got, want, "gap {gap}ε, clockwise {clockwise}");
        }
    }
}

/// The unit circle about the origin and one about `(d, 0)` whose
/// internal clearance is `g`: they stand `|d(1 − cos θ) − g|` apart at
/// angle `θ`.
fn near_concentric(d: f64, g: f64) -> [(Point2<f64>, f64); 2] {
    [
        (Point2::new(0.0, 0.0), 1.0),
        (Point2::new(d, 0.0), 1.0 - d + g),
    ]
}

fn rim((c, r): (Point2<f64>, f64), angle: f64) -> Point2<f64> {
    Point2::new(c.x + r * angle.cos(), c.y + r * angle.sin())
}

fn arc((centre, radius): (Point2<f64>, f64), sweep: f64) -> Segment<f64> {
    Segment::Arc(Arc2 {
        centre,
        radius,
        sweep,
    })
}

/// The angle about `centre` from `p` to `q`, the short way round.
fn turn_about((centre, _): (Point2<f64>, f64), p: Point2<f64>, q: Point2<f64>) -> f64 {
    let (u, v) = (p - centre, q - centre);
    u.perp_dot(v).atan2(u.dot(v))
}

/// **Arcs on circles tangent within ε.** Out along the unit circle from
/// `from` to `to`, and back along the other. With the tangency (angle 0)
/// at a corner the arcs are within ε of each other between it and the
/// far corner, an overlap although each corner reads as a cusp; with it
/// between the corners the pair is the tangency it always was.
#[test]
fn arcs_tangent_at_a_corner_or_between_two_are_no_loop() {
    let [one, two] = near_concentric(17.0 * eps(), -0.5 * eps());
    for (from, to, want) in [
        (0.0, 0.1, Read::Overlap),
        (-0.1, 0.0, Read::Overlap),
        (-0.1, 0.1, Read::Tangency),
    ] {
        let (v, w) = (rim(one, from), rim(one, to));
        let p = one_loop(ProfileLoop::new([
            (v, arc(one, to - from)),
            (w, arc(two, turn_about(two, w, v))),
        ]));
        assert_eq!(read(&p), want, "corners at {from} and {to}");
    }
}

/// **Arcs that share both corners and go round opposite ways are a
/// loop**, on the same circles: a disc, whose arcs meet at the corners
/// and nowhere else although the circles stay within ε between them.
#[test]
fn arcs_the_two_ways_round_near_concentric_circles_bound_a_disc() {
    let [one, two] = near_concentric(17.0 * eps(), -0.5 * eps());
    let (v, w) = (rim(one, 0.1), rim(one, 0.2));
    let long = core::f64::consts::TAU - turn_about(two, v, w);
    for (sweeps, reversed) in [
        ((0.1, long), false),
        (
            (
                0.1 - core::f64::consts::TAU,
                -(core::f64::consts::TAU - long),
            ),
            true,
        ),
    ] {
        let p = one_loop(ProfileLoop::new([
            (v, arc(one, sweeps.0)),
            (w, arc(two, sweeps.1)),
        ]));
        assert_eq!(read(&p), Read::Valid { reversed }, "sweeps {sweeps:?}");
    }
}

/// **A corner and a crossing past it.** The circles cross 0.24 rad
/// either side of angle 0 and stay within ε between. Both arcs leave a
/// corner at one crossing: past the other they cross, and where the
/// second stops short of it the two still overlap over all it covers.
#[test]
fn arcs_leaving_a_crossing_refuse_whether_or_not_they_reach_the_next() {
    let (d, g) = (17.0 * eps(), 0.5 * eps());
    let [one, two] = near_concentric(d, g);
    // Where `1 − 2d·cos θ + d² = (1 − d + g)²`.
    let at = (1.0 - g * (1.0 - d + 0.5 * g) / d).acos();
    for (sweep, want) in [
        (0.3, Read::Overlap),
        (0.45, Read::Overlap),
        (1.6, Read::Crossing),
    ] {
        let (v, w) = (rim(one, at), rim(two, at - sweep));
        let p = one_loop(ProfileLoop::new([
            (rim(one, at - 2.0), arc(one, 2.0)),
            (v, arc(two, turn_about(two, v, w))),
            (w, Segment::Line),
        ]));
        assert_eq!(read(&p), want, "second arc through {sweep}");
    }
}

/// **A shallow arc and its chord**: the arc's bow is the gap, and it is
/// read when the arc is ([`profile::Gate::SegmentStraightness`]). In
/// band it escalates there, and past the band the loop is real.
#[test]
fn an_arc_and_its_chord_are_a_loop_by_the_bow() {
    // Short, so the arc's radius (10⁶ε) places the crossings at the
    // corners to far below ε.
    let chord = 1e4 * eps();
    let bowed = |bow: f64| {
        one_loop(bulge_loop(vec![
            (Point2::new(0.0, 0.0), 2.0 * bow * eps() / chord),
            (Point2::new(chord, 0.0), 0.0),
        ]))
    };
    for bow in [2.0, 9.8] {
        match bowed(bow).validate(Tol::witness()) {
            Err(ProfileError::Escalated { source, .. }) => {
                assert_eq!(source.predicate, Some("segment_straightness"));
            }
            other => panic!("bow {bow}ε: {:?}", other.map(|_| "valid")),
        }
    }
    let flat = bowed(0.5).validate(Tol::witness());
    assert!(flat.is_err(), "an arc within ε of its chord is no loop");
    for bow in [10.3, 14.0] {
        for side in [-1.0, 1.0] {
            // A positive bulge bows to the chord's right: out along it
            // and back along the chord is counterclockwise.
            assert_eq!(
                read(&bowed(side * bow)),
                Read::Valid {
                    reversed: side < 0.0
                },
                "bow {bow}ε, side {side}"
            );
        }
    }
}

/// **A small loop far from the origin runs the way it was drawn**: a
/// square 15ε on a side about a kilometre out along each axis, whose
/// shoelace about the origin would be differences of 10⁶ m² terms.
#[test]
fn a_small_loop_far_from_the_origin_keeps_its_orientation() {
    let (o, s) = (1000.0, 15.0 * eps());
    for (x, y) in [(o, o), (-o, 0.7 * o), (0.3 * o, -o)] {
        let square = |clockwise: bool| {
            let mut at = [(0.0, 0.0), (s, 0.0), (s, s), (0.0, s)];
            if clockwise {
                at.reverse();
            }
            one_loop(bulge_loop(
                at.iter()
                    .map(|(u, v)| (Point2::new(x + u, y + v), 0.0))
                    .collect(),
            ))
        };
        for clockwise in [false, true] {
            assert_eq!(
                verdict(&square(clockwise)),
                Read::Valid {
                    reversed: clockwise
                },
                "at ({x}, {y}), clockwise {clockwise}"
            );
        }
    }
}

/// **A loop too large for ε to state its area refuses.** Three corners
/// about 10⁶ m out, stored on one line to the last bit, decided apart
/// from each other's segments only by rounding that 1e-12 is finer than.
#[test]
fn a_loop_whose_coordinates_state_no_area_refuses() {
    let p = one_loop(bulge_loop(vec![
        (Point2::new(520240.0343475459, 462469.3579562903), 0.0),
        (Point2::new(1176778.6238010009, 586209.8574867428), 0.0),
        (Point2::new(1024876.5760196701, 557580.2604240509), 0.0),
    ]));
    let got = p.validate(Tol::witness()).map(|_| ());
    if (eps() - 1e-12).abs() < 1e-15 {
        assert_eq!(got, Err(ProfileError::SliverLoop { loop_index: 0 }));
    } else {
        assert!(
            matches!(got, Err(ProfileError::NonSimple { .. })),
            "within ε of one line: {got:?}"
        );
    }
}

/// **No loop of two arcs within ε of each other validates, and each that
/// does runs the way it was drawn**: a search over chords up to 1 m, bulges to 0.42 and gaps from 0.01ε to 30ε, any way round and
/// anywhere in the unit square.
#[test]
fn no_two_arcs_within_eps_of_each_other_bound_a_loop() {
    let mut rng = fuzz::start("two-arc-lens-gap");
    // The shortest chord's shallowest bow is 20ε, so every arc is one.
    let shortest = (2000.0 * eps()).max(1e-4).log10();
    for _ in 0..fuzz::scaled(4_000) {
        let length = 10f64.powf(rng.range(shortest, 0.0));
        let b = rng.range(0.02, 0.42);
        let gap = 10f64.powf(rng.range(-2.0, 1.5));
        let turn = rng.range(0.0, core::f64::consts::TAU);
        let clockwise = rng.range(0.0, 1.0) < 0.5;
        let p0 = Point2::new(rng.range(0.0, 1.0), rng.range(0.0, 1.0));
        let p1 = Point2::new(p0.x + length * turn.cos(), p0.y + length * turn.sin());
        let what = format!(
            "chord {length:e}, bulge {b}, gap {gap}ε, clockwise {clockwise} — {}",
            fuzz::replay()
        );
        match verdict(&lens(p0, p1, b, gap * eps(), clockwise)) {
            Read::Valid { reversed } => {
                assert!(gap > 9.0, "validates: {what}");
                assert_eq!(reversed, clockwise, "runs the wrong way: {what}");
            }
            Read::Other(e) => panic!("{e}: {what}"),
            Read::Overlap | Read::Crossing | Read::Tangency | Read::Undecided(_) => {}
        }
    }
}
