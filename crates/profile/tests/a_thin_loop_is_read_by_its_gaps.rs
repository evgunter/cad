//! **A thin loop is read by its gaps, and nothing else reads its
//! width.** A loop within ε of itself throughout is no loop: two arcs
//! whose middles meet are an overlap, and a third corner on
//! the segment opposite it is a touch. A gap in band refuses as
//! undecided; and past it the loop is real, however small its area over
//! its perimeter, and runs the way it was drawn.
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
    /// The first segment and this one touch.
    Touch(usize),
    /// The first segment's pair with either other, or the first two's
    /// joint, escalated on this predicate.
    Undecided(geom_core::Predicate),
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
            ContactKind::Touch => Read::Touch(1),
        },
        Err(ProfileError::NonSimple {
            first,
            second,
            kind: ContactKind::Touch,
        }) if (first, second) == (sref(0), sref(2)) => Read::Touch(2),
        Err(ProfileError::TangentialContact { first, second }) if (first, second) == pair => {
            Read::Tangency
        }
        Err(ProfileError::Escalated {
            site: EscalationSite::SegmentPair(first, second),
            source,
            ..
        }) if [pair, (sref(1), sref(0)), (sref(0), sref(2))].contains(&(first, second)) => {
            Read::Undecided(source.predicate.unwrap_or(geom_core::UNNAMED_PREDICATE))
        }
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
/// overlap, unless the arcs' turn at a corner, four times the gap, is
/// undecided first; in band undecided; and past the band a loop. The
/// rows past it are 7 to 10ε wide by area over perimeter, and each runs
/// the way it was drawn. Between the gaps listed, and below 1e-9 only, some
/// read a crossing (`work/planar/a-crossing-of-near-concentric-arcs-at-their-shared-corner-is-read-as-a-second-contact.md`).
#[test]
fn two_arcs_over_one_chord_are_a_loop_by_their_gap() {
    for (gap, refuses) in [
        (0.05, Some(Read::Overlap)),
        (0.2, Some(Read::Overlap)),
        (
            0.3,
            Some(Read::Undecided(profile::Gate::PathJunctionTurn.erased())),
        ),
        (
            0.98,
            Some(Read::Undecided(profile::Gate::PathJunctionTurn.erased())),
        ),
        (
            1.02,
            Some(Read::Undecided(
                profile::Gate::CarrierCirclesInternal.erased(),
            )),
        ),
        (
            5.0,
            Some(Read::Undecided(
                profile::Gate::CarrierCirclesInternal.erased(),
            )),
        ),
        (
            9.8,
            Some(Read::Undecided(
                profile::Gate::CarrierCirclesInternal.erased(),
            )),
        ),
        (10.2, None),
        (12.0, None),
        (14.0, None),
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
/// second stops short of it, its far end is on the first. At the least ε
/// the shared corner itself is read as a crossing, so each refuses there
/// as one (`work/planar/a-crossing-of-near-concentric-arcs-at-their-shared-corner-is-read-as-a-second-contact.md`).
#[test]
fn arcs_leaving_a_crossing_refuse_whether_or_not_they_reach_the_next() {
    let (d, g) = (17.0 * eps(), 0.5 * eps());
    let [one, two] = near_concentric(d, g);
    // Where `1 − 2d·cos θ + d² = (1 − d + g)²`.
    let at = (1.0 - g * (1.0 - d + 0.5 * g) / d).acos();
    let short = if eps() == test_utils::least_eps() {
        Read::Crossing
    } else {
        Read::Touch(1)
    };
    for (sweep, want) in [(0.3, short.clone()), (0.45, short), (1.6, Read::Crossing)] {
        let (v, w) = (rim(one, at), rim(two, at - sweep));
        let p = one_loop(ProfileLoop::new([
            (rim(one, at - 2.0), arc(one, 2.0)),
            (v, arc(two, turn_about(two, v, w))),
            (w, Segment::Line),
        ]));
        assert_eq!(read(&p), want, "second arc through {sweep}");
    }
}

/// Out along the unit circle from the angle `from` to `to`, and back on
/// two arcs tangent to it at those ends, which meet at the angle `at`,
/// `gap`ε outside it.
fn tangent_at_both_ends((from, to): (f64, f64), at: f64, gap: f64) -> Profile<f64> {
    let one = (Point2::new(0.0, 0.0), 1.0);
    let corner = rim((one.0, 1.0 + gap * eps()), at);
    // The circle through `corner` tangent to the unit circle at `q`.
    let along = |q: Point2<f64>| {
        let v = corner - q;
        let radius = -v.dot(v) / (2.0 * v.dot(q - one.0));
        (
            Point2::new(q.x * (1.0 - radius), q.y * (1.0 - radius)),
            radius,
        )
    };
    let (start, end) = (rim(one, from), rim(one, to));
    let (back, home) = (along(end), along(start));
    one_loop(ProfileLoop::new([
        (start, arc(one, to - from)),
        (end, arc(back, turn_about(back, end, corner))),
        (corner, arc(home, turn_about(home, corner, start))),
    ]))
}

/// **Three arcs, two of them along the first.** Each leaves an end of the
/// unit circle's arc tangent to it, and they meet at a corner off its
/// middle: within ε a touch, in band undecided, and past it a loop. Every
/// pair's circles meet at the corner the pair shares and nowhere else, so the third corner is on the arc
/// opposite and in no pair's reading.
#[test]
fn a_third_corner_on_the_arc_opposite_is_a_touch() {
    // Long enough for the arcs to bow past the band, short enough that
    // the circles stay apart by a multiple of ε.
    let half = (5e4 * eps()).cbrt().clamp(0.02, 0.05);
    for (gap, want) in [
        (0.2, Read::Touch(2)),
        (-0.2, Read::Touch(2)),
        (5.0, Read::Undecided(profile::Gate::CircleSide.erased())),
        (-5.0, Read::Undecided(profile::Gate::CircleSide.erased())),
        (12.0, Read::Valid { reversed: true }),
        (-12.0, Read::Valid { reversed: false }),
    ] {
        let p = tangent_at_both_ends((-half, half), 0.0, gap);
        assert_eq!(read(&p), want, "corner {gap}ε off the arc");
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
                assert_eq!(
                    source.predicate,
                    Some(profile::Gate::SegmentStraightness.erased())
                );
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

/// Three corners about 10⁶ m out at ε = 1e-12, stored on one line to the
/// last bit, and decided apart from each other's segments by rounding that
/// ε is finer than. At another ε the loop is that one scaled by the least
/// power of two at or above the tolerances' ratio, which moves no bit of
/// it and takes no turn at a corner nearer the band.
fn no_area() -> ProfileLoop<f64> {
    let scale = (eps() / 1e-12).log2().ceil().exp2();
    bulge_loop(
        [
            (520240.0343475459, 462469.3579562903),
            (1176778.6238010009, 586209.8574867428),
            (1024876.5760196701, 557580.2604240509),
        ]
        .map(|(x, y)| (Point2::new(scale * x, scale * y), 0.0))
        .to_vec(),
    )
}

/// **A loop too large for ε to state its area refuses** ([`no_area`]).
#[test]
fn a_loop_whose_coordinates_state_no_area_refuses() {
    assert_eq!(
        one_loop(no_area()).validate(Tol::witness()).map(|_| ()),
        Err(ProfileError::SliverLoop { loop_index: 0 })
    );
}

/// **A region apart from it hides no sliver**: two outer loops are two
/// regions, so what refuses is the sliver, wherever it is written.
#[test]
fn a_sliver_beside_another_region_is_the_refusal() {
    let square = || {
        let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        bulge_loop(corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec())
    };
    for (loops, loop_index) in [
        (vec![square(), no_area()], 1),
        (vec![no_area(), square()], 0),
    ] {
        let p = Profile::new(SketchPlane::xy(), loops);
        assert_eq!(
            p.validate(Tol::witness()).map(|_| ()),
            Err(ProfileError::SliverLoop { loop_index })
        );
    }
}

/// A stored loop's boundary, sampled: what the oracle measures.
struct Drawn {
    segments: Vec<Vec<Point2<f64>>>,
    stored: Vec<(Point2<f64>, Point2<f64>, Segment<f64>)>,
}

impl Drawn {
    fn of(p: &Profile<f64>) -> Self {
        let lp = &p.loops[0];
        let (vertices, segments) = (lp.vertices(), lp.segments());
        let stored: Vec<_> = (0..vertices.len())
            .map(|i| (vertices[i], vertices[(i + 1) % vertices.len()], segments[i]))
            .collect();
        let sampled = stored
            .iter()
            .map(|&(a, b, segment)| {
                (0..=STEPS)
                    .map(|k| {
                        let t = f64::from(k) / f64::from(STEPS);
                        match segment {
                            Segment::Line => a.lerp(b, t),
                            Segment::Arc(Arc2 { centre, sweep, .. }) => {
                                let (sin, cos) = (sweep * t).sin_cos();
                                let u = a - centre;
                                Point2::new(
                                    centre.x + u.x * cos - u.y * sin,
                                    centre.y + u.x * sin + u.y * cos,
                                )
                            }
                            profile::Segment::Ellipse(_) => profile::test_support::no_ellipse_arc(),
                        }
                    })
                    .collect()
            })
            .collect();
        Self {
            segments: sampled,
            stored,
        }
    }

    /// The farthest any sample stands from every segment but its own: a
    /// loop within ε of itself throughout reads at most ε.
    fn width(&self) -> f64 {
        let mut widest = 0.0f64;
        for (i, points) in self.segments.iter().enumerate() {
            for &q in points {
                let nearest = self
                    .stored
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, segment)| distance_to(segment, q))
                    .fold(f64::INFINITY, f64::min);
                widest = widest.max(nearest);
            }
        }
        widest
    }

    /// The enclosed area, signed, as `½∮(ρ² − 1) dθ` about the origin and
    /// a unit disc for each time round it: beside the unit circle, a sum
    /// of terms of the area's own size.
    fn area(&self) -> f64 {
        let origin = Point2::new(0.0, 0.0);
        let off = |q: Point2<f64>| {
            let rho = q.x.hypot(q.y);
            0.5 * (rho - 1.0) * (rho + 1.0)
        };
        let (mut area, mut turned) = (0.0, 0.0);
        for w in self.segments.iter().flat_map(|points| points.windows(2)) {
            let by = turn_about((origin, 1.0), w[0], w[1]);
            area += 0.5 * (off(w[0]) + off(w[1])) * by;
            turned += by;
        }
        area + core::f64::consts::PI * (turned / core::f64::consts::TAU).round()
    }
}

const STEPS: u32 = 32;

/// A point's distance from a stored segment.
fn distance_to(&(a, b, segment): &(Point2<f64>, Point2<f64>, Segment<f64>), q: Point2<f64>) -> f64 {
    let ends = q.distance(a).min(q.distance(b));
    match segment {
        Segment::Line => {
            let (u, w) = (b - a, q - a);
            let t = u.dot(w) / u.dot(u);
            if (0.0..=1.0).contains(&t) {
                (u.perp_dot(w) / u.norm()).abs()
            } else {
                ends
            }
        }
        Segment::Arc(Arc2 {
            centre,
            radius,
            sweep,
        }) => {
            let mut turned = turn_about((centre, radius), a, q);
            if turned * sweep < 0.0 {
                turned += core::f64::consts::TAU.copysign(sweep);
            }
            if turned.abs() <= sweep.abs() {
                (q.distance(centre) - radius).abs()
            } else {
                ends
            }
        }
        profile::Segment::Ellipse(_) => profile::test_support::no_ellipse_arc(),
    }
}

/// A loop of two to five arcs out along the unit circle and back, each
/// corner and each arc's middle some ε off it, and each stored circle up
/// to an ε off its own corners.
fn beside_an_arc(rng: &mut fuzz::Rng) -> Profile<f64> {
    let count = [2, 2, 3, 3, 4, 5][rng.below(6)];
    let span = 10f64.powf(rng.range(-1.5, 0.3));
    let wide = 10f64.powf(rng.range(-1.5, 1.5)) * eps();
    let (corners_off, stored_off) = (rng.below(2), rng.below(2));
    let mut between: Vec<f64> = (2..count).map(|_| rng.range(0.1, 0.9)).collect();
    between.sort_by(f64::total_cmp);
    let (out, mut back): (Vec<f64>, Vec<f64>) =
        between.into_iter().partition(|_| rng.below(2) == 0);
    back.reverse();
    let start = rng.range(0.0, core::f64::consts::TAU);
    let mut angles: Vec<f64> = [vec![0.0], out, vec![1.0], back]
        .concat()
        .into_iter()
        .map(|t| start + span * t)
        .collect();
    if rng.below(2) == 0 {
        angles.reverse();
    }
    let unit = (Point2::new(0.0, 0.0), 1.0);
    let corners: Vec<Point2<f64>> = angles
        .iter()
        .map(|&t| match corners_off {
            0 => rim(unit, t),
            _ => rim((unit.0, 1.0 + rng.range(-1.0, 1.0) * wide), t),
        })
        .collect();
    let bulged = (0..count).map(|i| {
        let (a, b) = (corners[i], corners[(i + 1) % count]);
        let middle = rim(
            (unit.0, 1.0 + rng.range(-1.0, 1.0) * wide),
            0.5 * (angles[i] + angles[(i + 1) % count]),
        );
        let chord = b - a;
        let bow = chord.perp_dot(middle - a) / chord.norm();
        (a, -2.0 * bow / chord.norm())
    });
    let lp = bulge_loop(bulged.collect());
    let mut nudge = |x: f64| x + rng.range(-0.4, 0.4) * eps();
    one_loop(match stored_off {
        0 => lp,
        _ => ProfileLoop::new(
            lp.vertices()
                .iter()
                .zip(lp.segments())
                .map(|(&v, &segment)| match segment {
                    Segment::Line => (v, segment),
                    Segment::Arc(Arc2 {
                        centre,
                        radius,
                        sweep,
                    }) => (
                        v,
                        Segment::Arc(Arc2 {
                            centre: Point2::new(nudge(centre.x), nudge(centre.y)),
                            radius: nudge(radius),
                            sweep,
                        }),
                    ),
                    profile::Segment::Ellipse(_) => profile::test_support::no_ellipse_arc(),
                })
                .collect::<Vec<_>>(),
        ),
    })
}

/// Two arcs from a corner where their circles stand within ε, one on the
/// unit circle and one on a circle 10 to 1000ε across from it, which
/// crosses it at a shallow angle or is tangent to it within ε from
/// inside. They share their far corner too, or a third segment joins
/// their ends.
fn from_a_corner_on_two_circles(rng: &mut fuzz::Rng) -> Profile<f64> {
    let d = 10f64.powf(rng.range(1.0, 3.0)) * eps();
    let rho = match rng.below(2) {
        0 => rng.range(-0.95, 0.95) * d,
        _ => (d - rng.range(-1.5, 1.5) * eps()).copysign(rng.range(-1.0, 1.0)),
    };
    let one = (Point2::new(0.0, 0.0), 1.0);
    let two = (Point2::new(d, 0.0), 1.0 - rho);
    // The circles stand `ρ − d·cos θ` apart at angle `θ`.
    let crossing = (rho / d).clamp(-1.0, 1.0).acos();
    let reach = (eps() / (d * crossing.sin()).max(1e-300))
        .min((2.0 * eps() / d).sqrt())
        .min(1.0);
    let v = crossing + [0.0, rng.range(-1.2, 1.2)][rng.below(2)] * reach;
    let far = match rng.below(3) {
        0 => crossing + rng.range(-1.2, 1.2) * reach,
        1 => -crossing + rng.range(-1.2, 1.2) * reach,
        _ => v + rng.range(-1.0, 1.0) * 10f64.powf(rng.range(-2.0, 0.3)),
    };
    let start = rim(one, v);
    if rng.below(2) == 0 {
        let end = rim(one, far);
        return one_loop(ProfileLoop::new([
            (start, arc(one, turn_about(one, start, end))),
            (end, arc(two, turn_about(two, end, start))),
        ]));
    }
    let other = v + (far - v) * rng.range(0.3, 1.5);
    let (end, corner) = (rim(two, far), rim(one, other));
    let bulge = [0.0, (0.25 * (other - far)).tan()][rng.below(2)];
    let home = bulge_loop(vec![(end, bulge), (corner, 0.0)]);
    one_loop(ProfileLoop::new([
        (corner, arc(one, turn_about(one, corner, start))),
        (start, arc(two, turn_about(two, start, end))),
        (end, home.segments()[0]),
    ]))
}

/// Three arcs, two of them tangent to the first at its ends
/// ([`tangent_at_both_ends`]), either way round.
fn along_from_both_ends(rng: &mut fuzz::Rng) -> Profile<f64> {
    let span = 10f64.powf(rng.range(-1.5, 0.0)) * [-1.0, 1.0][rng.below(2)];
    let from = rng.range(0.0, core::f64::consts::TAU);
    let gap = 10f64.powf(rng.range(-1.5, 1.5)) * [-1.0, 1.0][rng.below(2)];
    let at = from + span * rng.range(0.3, 0.7);
    tangent_at_both_ends((from, from + span), at, gap)
}

/// **No loop within ε of itself throughout validates, and each that does
/// runs the way it was drawn**: a search over the three families above,
/// each loop's width and area measured on what is stored. A valid loop
/// is wider than the band, Kε, wherever it is widest, of which the
/// samples miss up to a tenth.
#[test]
fn no_loop_within_eps_of_itself_validates() {
    let mut rng = fuzz::start("thin-loop-width");
    let mut valid = [0u32; 3];
    for round in 0..fuzz::scaled(12_000) {
        let family = round % 3;
        let p = match family {
            0 => beside_an_arc(&mut rng),
            1 => from_a_corner_on_two_circles(&mut rng),
            _ => along_from_both_ends(&mut rng),
        };
        let Ok((_, structure)) = p.validate_recording(Tol::witness()) else {
            continue;
        };
        valid[family] += 1;
        let drawn = Drawn::of(&p);
        let what = || format!("family {family}, {:?} — {}", drawn.stored, fuzz::replay());
        let widest = drawn.width() / eps();
        assert!(widest > 8.5, "validates {widest}ε wide: {}", what());
        let area = drawn.area();
        let around: f64 = drawn
            .segments
            .iter()
            .flat_map(|points| points.windows(2))
            .map(|w| w[0].distance(w[1]))
            .sum();
        if area.abs() > 0.05 * eps() * around {
            assert_eq!(
                structure.loops[0].reversed,
                area < 0.0,
                "runs the wrong way, area {area:e}: {}",
                what()
            );
        }
    }
    assert!(valid.iter().all(|&n| n > 0), "no loop validates: {valid:?}");
}
