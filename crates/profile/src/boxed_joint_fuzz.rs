//! **What the plane reader answers of two segments that share a vertex, over a box**
//! (`crate::meeting::read`): a joint that it clears has no crossing at any member but
//! within the escalation of its vertex, and the outlines that people draw are cleared.
//!
//! In a file of its own so the per-file test gate can skip it without skipping the
//! reader's other rows.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/meeting.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/apart.rs",
    "crates/geom-brep/src/curve_pair/beside.rs",
    "crates/geom-brep/src/curve_pair/plane.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/curve_pair/span.rs",
    "crates/geom-core/src/tolerance.rs",
];

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Decide, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules,
    Tol, UnitVec2,
};
use test_utils::fuzz;

use crate::Segment;
use crate::meeting::{Lowered, read};
use crate::plane_differential::stored_apart;
use crate::seg::{Consistency, PairRefusal, Seg, SharedEnds, build_seg};
use crate::validate::{Meeting, meeting};

type Lane = Sym<Interval>;
type V2 = (f64, f64);

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `run` in a session of the symbolic tier.
fn in_session<R>(run: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), run).0
}

/// The parameter `name`, known to `c ± h`.
fn param(name: &str, c: f64, h: f64) -> Lane {
    if h == 0.0 {
        return Lane::from_f64(c);
    }
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
        c - h,
        c + h,
    )
}

/// The segment of a table's loop from `a` to `b`: `None` where its own checks refuse it,
/// over the box or as wrong.
fn built<T: Decide>(a: Point2<T>, b: Point2<T>, segment: Segment<T>, band: Band) -> Option<Seg<T>> {
    build_seg(a, b, segment, Consistency::Decide, band).ok()
}

fn dot(p: V2, q: V2) -> f64 {
    p.0 * q.0 + p.1 * q.1
}

fn cross(p: V2, q: V2) -> f64 {
    p.0 * q.1 - p.1 * q.0
}

fn unit(angle: f64) -> V2 {
    (angle.cos(), angle.sin())
}

/// **One leg of a joint, stated from the vertex**, its sizes in `sizes` and the rest
/// constants.
#[derive(Clone, Copy, Debug)]
enum Leg {
    /// A line away along `d`, of length `sizes[0]`.
    Line { d: V2 },
    /// An arc of semi-axes `sizes[0]` and `ratio` times it, along the axes. It is at the
    /// phase `at` at the vertex and turns by `sweep` away from it. Its far stored end is
    /// `far` off the carrier's place, and its near one `near` more off than that: so in
    /// zeros, whichever way round it is stored.
    Arc {
        ratio: f64,
        at: f64,
        sweep: f64,
        far: V2,
        near: V2,
    },
}

impl Leg {
    /// **The carrier's own end from the vertex**, in metres: the start's miss where the
    /// arc starts here, and the start's and the landing's where it stops here.
    fn own(self, stops: bool, zero: f64) -> V2 {
        match self {
            Self::Line { .. } => (0.0, 0.0),
            Self::Arc { far, near, .. } => {
                let share = if stops { 1.0 } else { 0.0 };
                (
                    -(near.0 + share * far.0) * zero,
                    -(near.1 + share * far.1) * zero,
                )
            }
        }
    }

    /// **The end of the arc that is run, from the vertex**: the stored one moved to pass
    /// through its start vertex, so off this one by what it lands off where it stops
    /// here.
    fn run(self, stops: bool, zero: f64) -> V2 {
        match self {
            Self::Arc { near, .. } if stops => (-near.0 * zero, -near.1 * zero),
            Self::Arc { .. } | Self::Line { .. } => (0.0, 0.0),
        }
    }

    /// The point of the leg, of size `size` and its end at `from`, at the share `t` of
    /// it: from the vertex, so that no radius cancels.
    fn at(self, t: f64, size: f64, from: V2) -> V2 {
        match self {
            Self::Line { d } => (t * size * d.0, t * size * d.1),
            Self::Arc {
                ratio, at, sweep, ..
            } => {
                let half = t * sweep / 2.0;
                let (c, s) = unit(at + half);
                let chord = 2.0 * half.sin() * size;
                (from.0 - chord * s, from.1 + chord * ratio * c)
            }
        }
    }

    /// **How far `q` is off the arc's carrier, signed, and whether it is beside the
    /// arc**, for a `q` near it.
    fn off(self, q: V2, size: f64, from: V2) -> (f64, bool) {
        let Self::Arc {
            ratio, at, sweep, ..
        } = self
        else {
            panic!("an arc");
        };
        let w = ((q.0 - from.0) / size, (q.1 - from.1) / (size * ratio));
        let u = unit(at);
        let place = (u.0 + w.0, u.1 + w.1);
        let climb = 2.0 * (place.0 / size).hypot(place.1 / (size * ratio));
        let turned = cross(u, w).atan2(1.0 + dot(u, w));
        // The way the arc leaves the vertex, counted a whole turn round.
        let gone = (turned * sweep.signum()).rem_euclid(TAU);
        ((dot(w, w) + 2.0 * dot(u, w)) / climb, gone < sweep.abs())
    }

    /// The segment at the scalar, from the vertex `v`, or into it where it `stops` there.
    fn seg<T: Decide>(
        self,
        v: Point2<T>,
        size: T,
        stops: bool,
        by: Consistency,
        band: Band,
    ) -> Option<Seg<T>> {
        let k = T::from_f64;
        let plus = |p: Point2<T>, (x, y): V2| Point2::new(p.x + k(x), p.y + k(y));
        let (other, segment) = match self {
            Self::Line { d } => (
                Point2::new(v.x + size * k(d.0), v.y + size * k(d.1)),
                Segment::Line,
            ),
            Self::Arc {
                ratio,
                at,
                sweep,
                far,
                ..
            } => {
                let on = |c: Point2<T>, phase: f64| {
                    let (x, y) = unit(phase);
                    Point2::new(c.x + size * k(x), c.y + size * k(ratio) * k(y))
                };
                let zero = band.zero();
                let place = plus(v, self.own(stops, zero));
                let (x, y) = unit(at);
                let centre = Point2::new(place.x - size * k(x), place.y - size * k(ratio) * k(y));
                // Where the arc starts there, its miss is the start's, and where it
                // stops there, the landing's past what the start's carries over.
                let miss = if stops { far } else { (0.0, 0.0) };
                let other = plus(on(centre, at + sweep), (miss.0 * zero, miss.1 * zero));
                let sweep = k(if stops { -sweep } else { sweep });
                let segment = if ratio == 1.0 {
                    Segment::Arc(Arc2 {
                        centre,
                        radius: size,
                        sweep,
                    })
                } else {
                    Segment::Ellipse(Ellipse2 {
                        centre,
                        principal: UnitVec2::exact_x(),
                        semi_u: size,
                        semi_v: size * k(ratio),
                        sweep,
                    })
                };
                (other, segment)
            }
        };
        let (a, b) = if stops { (other, v) } else { (v, other) };
        build_seg(a, b, segment, by, band).ok()
    }
}

/// **The farthest crossing of `other` with `arc`, of these sizes, past a lobe deeper
/// than `most`**, in metres from the vertex, and zero where there is none. Read by
/// walking `other` out from the vertex.
///
/// An arc that lands off its vertex is two curves, each within the zero of it: the one
/// stored, and that one moved to pass through its start vertex, which is the one that is
/// run. A crossing that the one has and not the other is made by what its ends are off by,
/// and is none here: the nearer of the two's is told.
fn farthest(arc: Leg, other: Leg, sizes: [f64; 2], stops: bool, (zero, most): (f64, f64)) -> f64 {
    // The arcs as they are run, each from its stored start; and as they are stored.
    let run = [arc.run(stops, zero), other.run(!stops, zero)];
    let stored = [arc.own(stops, zero), other.own(!stops, zero)];
    [run, stored]
        .map(|from| farthest_from(arc, other, sizes, from, most))
        .into_iter()
        .fold(f64::INFINITY, f64::min)
}

/// [`farthest`] of the two carriers whose own ends stand at `from` of the vertex.
fn farthest_from(arc: Leg, other: Leg, sizes: [f64; 2], from: [V2; 2], most: f64) -> f64 {
    let off = |t: f64| {
        let q = other.at(t, sizes[1], from[1]);
        let (gap, beside) = arc.off(q, sizes[0], from[0]);
        (gap, beside, q.0.hypot(q.1))
    };
    const STEPS: i32 = 400;
    let mut before = off(0.0);
    let (mut deep, mut far) = (before.0.abs(), 0.0);
    // From 1e-11 of the leg to its end.
    for k in 0..=STEPS {
        let t = 10.0_f64.powf(11.0 * (f64::from(k) / f64::from(STEPS) - 1.0));
        let here = off(t);
        if before.0 * here.0 < 0.0 && before.1 && here.1 && deep > most {
            far = before.2;
        }
        deep = deep.max(here.0.abs());
        before = here;
    }
    far
}

/// **A joint that the reader clears over a box has no crossing at a member but within
/// the escalation of the vertex, or where the two stay within the zero of each other
/// from the vertex to there** ([`read`] says why that is the corner's own).
///
/// An arc of a circle or an ellipse, and a line or another arc, in either order and
/// either way round, the vertex and the size of each known to a box from none to a tenth
/// of a metre. Each end of an arc is stored up to a zero off, in any direction, which is
/// all that its checks allow. A quarter of the arcs are of some tens of zeros, where a
/// lobe deeper than the zero closes just past the escalation. Three kinds of turn:
///
/// - **all but smooth**, the line cutting the arc again from a zero to a third of a metre
///   from the vertex, half of them with each end stored where it is;
/// - **sharp**, down to a thousandth of a radian between the two, where ends that stand
///   past each other cross far down the legs;
/// - any.
///
/// An arc that its checks refuse at a member is none that a profile hands over: the joint
/// is not counted, another is drawn, and how many is told.
///
/// Red where the reader takes both roots of a line for the joint wherever one is.
#[test]
fn a_joint_cleared_over_a_box_crosses_nowhere_else_at_any_member() {
    let (cleared, crossed) = judged(fuzz::scaled(150), |ellipses| !ellipses);
    if fuzz::scaled(150) >= 150 {
        let wide: usize = cleared.iter().map(|[_, wide]| wide).sum();
        assert!(
            wide > 0
                && cleared.iter().all(|[narrow, _]| *narrow > 0)
                && crossed.iter().sum::<usize>() > 0,
            "premise: joints are cleared over a wide box, each kind of turn is cleared, and \
             some cross: {cleared:?}, {crossed:?}"
        );
    }
}

/// [`a_joint_cleared_over_a_box_crosses_nowhere_else_at_any_member`] of an ellipse arc
/// and another arc. Over a narrow box, or beside a short arc, one read takes up to a
/// minute
/// (`work/ovoid/a-boxed-ellipse-arc-beside-an-arc-takes-up-to-a-minute-to-read.md`).
#[test]
fn a_joint_of_an_ellipse_arc_and_an_arc_cleared_over_a_box_crosses_nowhere_else() {
    judged(fuzz::scaled(40), |ellipses| ellipses);
    // Few that are drawn are cleared over a wide box, so one that is stands here by name:
    // a square corner.
    let none = (0.0, 0.0);
    let arc = |ratio, at, sweep| Leg::Arc {
        ratio,
        at,
        sweep,
        far: none,
        near: none,
    };
    let legs = [arc(0.5, 0.0, 1.2), arc(1.0, -PI / 2.0, 1.0)];
    for swapped in [false, true] {
        let read = held((legs, [1.0, 0.8], 0.01, (false, swapped)), &[], band());
        assert_eq!(read, Some((true, false)), "swapped {swapped}");
    }
}

/// How the legs `arc` and `other` from `v`, of the sizes `[size, long]`, are read: the arc
/// stops at `v` where `stops`, and is the second of the two where `swapped`. `None` where
/// one is no segment.
fn joined<T: geom::StoresFoot>(
    (arc, other): (Leg, Leg),
    v: Point2<T>,
    [size, long]: [T; 2],
    (stops, swapped): (bool, bool),
    ends: SharedEnds,
    by: Consistency,
    band: Band,
) -> Option<Result<Meeting, PairRefusal>> {
    let arc = arc.seg(v, size, stops, by, band)?;
    let other = other.seg(v, long, !stops, by, band)?;
    let pair = if swapped { [other, arc] } else { [arc, other] };
    Some(
        Lowered::of(&[pair.into()])
            .spans([(0, 0), (0, 1)])
            .and_then(|two| read(two, &[ends], band)),
    )
}

/// **A joint that a box clears is clear at each member, in truth and as `f64` reads it**:
/// two legs of the sizes, known to `wide` as their vertex is, read as [`joined`] has them
/// and at the box's corners, its middle and `more`. Two that are no ellipse arc's are
/// cleared alike whichever is named first; of an arc or a line shorter than ten thousand
/// zeros, the one order may leave open what the other clears, and never finds a meeting.
/// Whether it is cleared, and whether it crosses; `None` where a segment's own checks
/// refuse it at one of them.
fn held(
    ([arc, other], [size, long], wide, (stops, swapped)): Joint,
    more: &[(f64, f64)],
    band: Band,
) -> Option<(bool, bool)> {
    let zero = band.zero();
    let ends = if stops == swapped {
        SharedEnds::StartToEnd
    } else {
        SharedEnds::EndToStart
    };
    let over_the_box = |swapped, ends, by| {
        in_session(|| {
            let v = Point2::new(param("x", 0.3, wide), param("y", -0.2, wide));
            let sizes = [param("size", size, wide), param("long", long, wide)];
            let met = joined((arc, other), v, sizes, (stops, swapped), ends, by, band)?;
            Some(met)
        })
    };
    // A member is read as a table's: its segments' own checks are asked.
    let mut read = Vec::new();
    for &(x, y) in MEMBERS.iter().chain(more) {
        let v = Point2::new(0.3 + y * wide, -0.2 + x * wide);
        let sizes = [size + x * wide, long + y * wide];
        let way = (stops, swapped);
        let met = joined((arc, other), v, sizes, way, ends, Consistency::Decide, band)?;
        read.push(((x, y), sizes, met));
    }
    // Over the box too, or, where that leaves them open, as the construction's that
    // decided them at each member.
    let (clear, by) = [Consistency::Decide, Consistency::ByConstruction]
        .into_iter()
        .find_map(|by| Some((over_the_box(swapped, ends, by)?, by)))?;
    let cleared = |met: &_| matches!(met, Ok(Meeting::Clear));
    let (clear, met) = (cleared(&clear), clear);
    let ellipse = |leg: Leg| matches!(leg, Leg::Arc { ratio, .. } if ratio != 1.0);
    if !(ellipse(arc) || ellipse(other)) {
        let back = match ends {
            SharedEnds::StartToEnd => SharedEnds::EndToStart,
            _ => SharedEnds::StartToEnd,
        };
        let other_way = over_the_box(!swapped, back, by).expect("the same two segments");
        let short = size.min(long) < 1e4 * zero;
        assert!(
            cleared(&other_way) == clear || (short && (met.is_err() || other_way.is_err())),
            "{met:?}, and {other_way:?} named the other way round: {arc:?} of {size:e} and \
             {other:?} of {long:e} to ±{wide:e}, stops {stops}, swapped {swapped} — {}",
            fuzz::replay()
        );
    }
    let mut crosses = false;
    for ((x, y), sizes, met) in read {
        let label = || {
            format!(
                "{arc:?} of {size:e} and {other:?} of {long:e} to ±{wide:e} at ({x}, {y}), the \
                 first {} there, swapped {swapped} — {}",
                if stops { "stops" } else { "starts" },
                fuzz::replay()
            )
        };
        assert!(
            !clear || matches!(met, Ok(Meeting::Clear)),
            "cleared over a box, and a member reads {met:?}: {}",
            label()
        );
        let stored = stored_apart(sizes, 0.4 + 2.0 * wide);
        let past = farthest(arc, other, sizes, stops, (zero, zero + stored));
        assert!(
            !(clear && past > band.escalate()),
            "cleared, and crosses {past:e} m from the vertex: {}",
            label()
        );
        crosses |= past > band.escalate();
    }
    Some((clear, crosses))
}

/// A box's middle and its corners, in its half widths.
const MEMBERS: [(f64, f64); 5] = [
    (0.0, 0.0),
    (1.0, 1.0),
    (1.0, -1.0),
    (-1.0, 1.0),
    (-1.0, -1.0),
];

/// Two legs, their sizes, how far each size and their vertex is known, and whether the
/// first stops there and is the second of the two read.
type Joint = ([Leg; 2], [f64; 2], f64, (bool, bool));

/// **An arc that starts a zero off its circle is not read as starting on it**: two joints
/// with a line, whose middle member is read as a crossing beside the vertex, and a box of
/// which must not be cleared. In either order.
///
/// Red where an arc's own start is said to stand at its vertex (`crate::seg::Landed`).
#[test]
fn a_joint_at_the_start_of_an_arc_off_its_circle_is_not_cleared() {
    let arc = |at, sweep, far, near| Leg::Arc {
        ratio: 1.0,
        at,
        sweep,
        far,
        near,
    };
    for (legs, sizes) in [
        (
            [
                arc(
                    5.182253766868704,
                    0.7336569089158425,
                    (0.4803324217262515, -0.13885519305591157),
                    (-0.5857149540752069, 0.7479558760867369),
                ),
                Leg::Line {
                    d: (0.8980645875426035, 0.43986361136371965),
                },
            ],
            [1.2204758596431975, 1.2808013131681775],
        ),
        (
            [
                arc(
                    0.3906832644923945,
                    2.080703726244445,
                    (0.4167629850996451, -0.2762401387395268),
                    (-0.9187651410163805, -0.24160011517619415),
                ),
                Leg::Line {
                    d: (-0.3087826048038603, 0.9511326421538392),
                },
            ],
            [0.7171673556130668, 2.484613901279176],
        ),
    ] {
        let wide = 1e-3;
        for (x, y) in MEMBERS {
            let v = Point2::new(0.3 + y * wide, -0.2 + x * wide);
            let of = [sizes[0] + x * wide, sizes[1] + y * wide];
            let (way, ends) = ((false, false), SharedEnds::StartToEnd);
            let met = joined(
                (legs[0], legs[1]),
                v,
                of,
                way,
                ends,
                Consistency::Decide,
                band(),
            );
            assert!(
                matches!(met, Some(Ok(Meeting::Crossing))),
                "premise: the member at ({x}, {y}) crosses: {met:?}"
            );
        }
        // Read in both orders by `held`.
        let read = held((legs, sizes, wide, (false, false)), &[], band());
        assert!(matches!(read, Some((false, _))), "{read:?}");
    }
}

/// Joints of `draws` drawn, of those that `takes` takes, told whether an ellipse arc
/// meets another arc. How many of each kind of turn the reader
/// clears, over a box within the escalation and past it, and how many cross.
fn judged(draws: usize, takes: impl Fn(bool) -> bool) -> ([[usize; 2]; 3], [usize; 3]) {
    let band = band();
    let (zero, escalation) = (band.zero(), band.escalate());
    let mut rng = fuzz::start("boxed-joint");
    let mut cleared = [[0usize; 2]; 3];
    let mut crossed = [0usize; 3];
    let mut refused = 0;
    let mut left = draws;
    while left > 0 {
        // In turn, so that no seed leaves one out.
        let kind = left % 3;
        // Half of the smooth joints are stored where they are: their roots are the joint's
        // by the numbers alone.
        let exact = kind == 0 && left.is_multiple_of(2);
        let any_arc = |rng: &mut fuzz::Rng, at: f64| {
            let mut miss = || {
                let off = [0.0, 0.5, 0.95][rng.below(3)];
                let (x, y) = unit(rng.range(0.0, TAU));
                (x * off, y * off)
            };
            let (far, near) = (miss(), miss());
            let ratio = if rng.below(2) == 0 {
                1.0
            } else {
                rng.range(0.3, 1.7)
            };
            let sweep = rng.range(0.3, 3.0) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let size = if rng.below(4) == 0 {
                rng.log_uniform(30.0, 3_000.0) * zero
            } else {
                rng.range(0.4, 2.0)
            };
            let none = (0.0, 0.0);
            let (far, near) = if exact { (none, none) } else { (far, near) };
            let arc = Leg::Arc {
                ratio,
                at,
                sweep,
                far,
                near,
            };
            // The arc's way out of the vertex, and how it bends there.
            let (c, s) = unit(at);
            let away = (-s * sweep.signum(), ratio * c * sweep.signum());
            let bend = ratio / away.0.hypot(away.1).powi(3) / size * sweep.signum();
            (arc, size, away, bend)
        };
        let at = rng.range(0.0, TAU);
        let (arc, size, away, bend) = any_arc(&mut rng, at);
        let turn = match kind {
            0 => {
                // The line's chord `x` of the arc's circle there turns by `x/2` of its
                // curvature.
                let x = rng.log_uniform(zero, size / 3.0);
                x * bend / 2.0 + if rng.below(2) == 0 { 0.0 } else { PI }
            }
            1 => rng.log_uniform(1e-3, 0.5) * if rng.below(2) == 0 { 1.0 } else { -1.0 },
            _ => rng.range(-PI, PI),
        };
        let d = unit(away.1.atan2(away.0) + turn);
        let (other, long) = if rng.below(2) == 0 {
            (Leg::Line { d }, rng.range(0.5, 3.0))
        } else {
            let (mut second, long, ..) = any_arc(&mut rng, 0.0);
            // Its phase is where it leaves the vertex along `d`.
            if let Leg::Arc {
                ratio, at, sweep, ..
            } = &mut second
            {
                *at = (-d.0 * sweep.signum()).atan2(d.1 * sweep.signum() / *ratio);
            }
            (second, long)
        };
        let least = size.min(long);
        let wide = [0.0, 3.0 * zero, 1e-3, 0.01, 0.1][rng.below(5)].min(least / 4.0);
        let round = |leg: Leg| matches!(leg, Leg::Arc { ratio, .. } if ratio == 1.0);
        let ellipses = !matches!(other, Leg::Line { .. }) && !(round(arc) && round(other));
        if !takes(ellipses) {
            continue;
        }
        let stops = rng.below(2) == 0;
        let swapped = rng.below(2) == 0;
        let more: Vec<_> = (0..4)
            .map(|_| (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)))
            .collect();
        let of = ([arc, other], [size, long], wide, (stops, swapped));
        let Some((clear, crosses)) = held(of, &more, band) else {
            refused += 1;
            continue;
        };
        left -= 1;
        crossed[kind] += usize::from(crosses);
        cleared[kind][usize::from(wide > escalation)] += usize::from(clear);
    }
    eprintln!(
        "boxed-joint: cleared {cleared:?} (over no box or a narrow one, over a wide one), \
         crossed {crossed:?}, and {refused} more that a segment's own checks refused"
    );
    (cleared, crossed)
}

/// An outline's vertices, each with the segment that leaves it.
type Outline = Vec<(Point2<Lane>, Segment<Lane>)>;

/// **Outlines that people draw**, of the sizes `p`.
fn outline(name: &str, p: &[Lane]) -> Outline {
    let k = Lane::from_f64;
    let tall = param("tall", 1.1, 1e-3);
    let z = k(0.0);
    let at = Point2::new;
    let arc = |centre, radius, sweep: f64| {
        Segment::Arc(Arc2 {
            centre,
            radius,
            sweep: k(sweep),
        })
    };
    let ellipse = |centre, semi_u, semi_v, sweep: f64| {
        Segment::Ellipse(Ellipse2 {
            centre,
            principal: UnitVec2::exact_x(),
            semi_u,
            semi_v,
            sweep: k(sweep),
        })
    };
    let (l, r) = (p[0], p[1]);
    match name {
        "rectangle" => vec![
            (at(z, z), Segment::Line),
            (at(l, z), Segment::Line),
            (at(l, r), Segment::Line),
            (at(z, r), Segment::Line),
        ],
        // Two strips as wide as `r`, the long one of `2l`.
        "L" => vec![
            (at(z, z), Segment::Line),
            (at(l + l, z), Segment::Line),
            (at(l + l, r), Segment::Line),
            (at(r, r), Segment::Line),
            (at(r, l), Segment::Line),
            (at(z, l), Segment::Line),
        ],
        "slot" => vec![
            (at(z, -r), Segment::Line),
            (at(l, -r), arc(at(l, z), r, PI)),
            (at(l, r), Segment::Line),
            (at(z, r), arc(at(z, z), r, PI)),
        ],
        "D" => vec![
            (at(l - r, z), Segment::Line),
            (at(l + r, z), arc(at(l, z), r, PI)),
        ],
        "plate with a round bump" => {
            let (w, m) = (l + l, l);
            let h = k(1.5);
            vec![
                (at(z, z), Segment::Line),
                (at(w, z), Segment::Line),
                (at(w, h), Segment::Line),
                (at(m + r, h), arc(at(m, h), r, PI)),
                (at(m - r, h), Segment::Line),
                (at(z, h), Segment::Line),
            ]
        }
        "oval" => {
            let c = k(0.5_f64.sqrt());
            let (big, x, y) = (r + l / c, l + r * c, r * c);
            vec![
                (at(x, -y), arc(at(l, z), r, FRAC_PI_2)),
                (at(x, y), arc(at(z, -l), big, FRAC_PI_2)),
                (at(-x, y), arc(at(-l, z), r, FRAC_PI_2)),
                (at(-x, -y), arc(at(z, l), big, FRAC_PI_2)),
            ]
        }
        "half an ellipse on a line" => vec![
            (at(l - r, z), Segment::Line),
            (at(l + r, z), ellipse(at(l, z), r, tall, PI)),
        ],
        "slot of half ellipses" => vec![
            (at(z, -r), Segment::Line),
            (at(l, -r), ellipse(at(l, z), k(0.7), r, PI)),
            (at(l, r), Segment::Line),
            (at(z, r), ellipse(at(z, z), k(0.7), r, PI)),
        ],
        _ => panic!("no outline {name}"),
    }
}

/// `path` turned by `turn` about the origin.
fn turned(path: Outline, turn: f64) -> Outline {
    if turn == 0.0 {
        return path;
    }
    let (c, s) = (Lane::from_f64(turn.cos()), Lane::from_f64(turn.sin()));
    let about = |q: Point2<Lane>| Point2::new(q.x * c - q.y * s, q.x * s + q.y * c);
    path.into_iter()
        .map(|(q, segment)| {
            let segment = match segment {
                Segment::Line => Segment::Line,
                Segment::Arc(a) => Segment::Arc(Arc2 {
                    centre: about(a.centre),
                    ..a
                }),
                Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
                    centre: about(e.centre),
                    principal: UnitVec2::of_angle(Lane::from_f64(turn)),
                    ..e
                }),
            };
            (about(q), segment)
        })
        .collect()
}

/// The segments of `path`, a loop.
fn segments(path: &Outline, band: Band) -> Vec<Seg<Lane>> {
    let n = path.len();
    (0..n)
        .map(|i| {
            let ((a, segment), (b, _)) = (path[i], path[(i + 1) % n]);
            // An ellipse arc's landing is left open over a box of its chord: one comes to
            // the reader from a construction, which decides it.
            let by = match segment {
                Segment::Ellipse(_) => Consistency::ByConstruction,
                Segment::Line | Segment::Arc(_) => Consistency::Decide,
            };
            build_seg(a, b, segment, by, band)
                .unwrap_or_else(|why| panic!("segment {i} is none: {}", why.decision()))
        })
        .collect()
}

/// The ends that segments `i` and `j` of a loop of `n` share, `i` the first.
fn shared(i: usize, j: usize, n: usize) -> Vec<SharedEnds> {
    let mut ends = Vec::new();
    if j == i + 1 {
        ends.push(SharedEnds::EndToStart);
    }
    if (j + 1) % n == i {
        ends.push(SharedEnds::StartToEnd);
    }
    ends
}

/// How the pairs of `path` that are not cleared are, by their numbers, and those that are
/// cleared with a reading left undecided on the record. One that is refused has one.
fn uncleared(path: &Outline, band: Band) -> Vec<String> {
    let n = path.len();
    let loops = [segments(path, band)];
    let lowered = Lowered::of(&loops);
    let mut left = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let ends = shared(i, j, n);
            let bracket = Bracket::open();
            let met = lowered
                .spans([(0, i), (0, j)])
                .and_then(|two| read(two, &ends, band));
            let open: Vec<_> = (bracket.finish().escalations.iter())
                .map(|e| e.source.predicate)
                .collect();
            assert!(
                !(met.is_err() && open.is_empty()),
                "{i} and {j}: {met:?} leaves nothing on the record"
            );
            match met {
                Ok(Meeting::Clear) if open.is_empty() => {}
                other => left.push(format!("{i} and {j}: {other:?}, open {open:?}")),
            }
        }
    }
    left
}

/// **The outlines that people draw are cleared over a box**, along the axes and turned.
///
/// The first size is about 1.4 m, the second about 0.6 m, each known to none, to a
/// millimetre, and to the width that the row says.
///
/// Red where no segment's checks are told to the reader (every outline but a slot),
/// where a line's roots at a smooth joint are read apart (the slot turned, at ±0.1),
/// and where a direction along an axis is read as a vector over its length, or two spans'
/// nets are stated from the origin (the D of the small radius, each).
#[test]
fn an_outline_known_to_a_box_is_its_joints_alone() {
    let band = band();
    // A turn's cosine and sine are doubles, so the turned sizes are off by a rounding of
    // the box: at the finest zero that is past the escalation of a tenth of a metre.
    let turned_slot = if band.zero() < 1e-9 { 0.01 } else { 0.1 };
    for (name, sizes, wides) in [
        ("slot", (1.4, 0.6), [(0.0, 0.1), (0.4, turned_slot)]),
        ("D", (1.4, 0.6), [(0.0, 0.1), (0.4, 0.01)]),
        ("D", (1.8, 0.29), [(0.0, 0.1), (0.4, 0.01)]),
        (
            "plate with a round bump",
            (1.4, 0.6),
            [(0.0, 0.1), (0.4, 0.01)],
        ),
        ("oval", (1.4, 0.6), [(0.0, 0.01), (0.4, 0.01)]),
        (
            "half an ellipse on a line",
            (1.4, 0.6),
            [(0.0, 0.01), (0.4, 0.01)],
        ),
        (
            "slot of half ellipses",
            (1.4, 0.6),
            [(0.0, 0.1), (0.4, 0.01)],
        ),
    ] {
        for (turn, wide) in wides {
            for wide in [0.0, 1e-3, wide] {
                in_session(|| {
                    let p = [param("l", sizes.0, wide), param("r", sizes.1, wide)];
                    let left = uncleared(&turned(outline(name, &p), turn), band);
                    assert!(
                        left.is_empty(),
                        "{name} of {sizes:?} turned {turn}, ±{wide}: {left:?}"
                    );
                });
            }
        }
    }
}

/// **Two lines that the reader clears over a box meet at no member of it**, but at the
/// vertex that they share. Each end moves by itself, so the two turn over the box too.
/// A half of them share a vertex. A third of the rest all but touch or cross, one's end up
/// to four widths of the box off the other.
///
/// Red where one end's side alone is asked of two that share no end.
#[test]
fn two_lines_cleared_over_a_box_meet_at_no_member() {
    let band = band();
    let mut rng = fuzz::start("boxed-lines");
    let (mut cleared, mut met) = (0, 0);
    for n in 0..fuzz::scaled(40) {
        let wide = [3.0 * band.zero(), 1e-3, 0.01, 0.1][rng.below(4)];
        let mut point = || [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
        let (a, b, mut c, d) = (point(), point(), point(), point());
        if n % 3 == 0 {
            let (t, off) = (rng.range(0.0, 1.0), rng.range(-4.0, 4.0) * wide);
            let u = unit((b[1] - a[1]).atan2(b[0] - a[0]));
            c = [
                a[0] + t * (b[0] - a[0]) - off * u.1,
                a[1] + t * (b[1] - a[1]) + off * u.0,
            ];
        }
        let joined = n % 2 == 0;
        let long = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) > 4.0 * wide;
        let c = if joined { b } else { c };
        if !(long(a, b) && long(c, d)) {
            continue;
        }
        let ends: &[SharedEnds] = if joined {
            &[SharedEnds::EndToStart]
        } else {
            &[]
        };
        let clear = in_session(|| {
            let at = |p: [f64; 2], x, y| Point2::new(param(x, p[0], wide), param(y, p[1], wide));
            let (a, b) = (at(a, "ax", "ay"), at(b, "bx", "by"));
            let c = if joined { b } else { at(c, "cx", "cy") };
            let one = built(a, b, Segment::Line, band)?;
            let other = built(c, at(d, "dx", "dy"), Segment::Line, band)?;
            let met = Lowered::of(&[vec![one, other]])
                .spans([(0, 0), (0, 1)])
                .and_then(|two| read(two, ends, band));
            Some(matches!(met, Ok(Meeting::Clear)))
        });
        if clear != Some(true) {
            continue;
        }
        cleared += 1;
        for _ in 0..40 {
            let mut moved = |p: [f64; 2]| p.map(|x| x + wide * [-1.0, 0.0, 1.0][rng.below(3)]);
            let (a, b, d) = (moved(a), moved(b), moved(d));
            let c = if joined { b } else { moved(c) };
            let side = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
                cross((q[0] - p[0], q[1] - p[1]), (r[0] - p[0], r[1] - p[1]))
            };
            let crosses = if joined {
                // They lie along each other.
                side(a, b, d) == 0.0
                    && dot((a[0] - b[0], a[1] - b[1]), (d[0] - b[0], d[1] - b[1])) > 0.0
            } else {
                side(a, b, c) * side(a, b, d) <= 0.0 && side(c, d, a) * side(c, d, b) <= 0.0
            };
            assert!(
                !crosses,
                "cleared to ±{wide:e}, and {a:?} {b:?} meets {c:?} {d:?}: {}",
                fuzz::replay()
            );
        }
        met += usize::from(wide > 1e-4);
    }
    assert!(
        met > 0,
        "premise: some are cleared over a wide box, of {cleared}"
    );
}

/// The outline `name` of the sizes `l` and `r`, turned, its place and both sizes known to
/// `wide`.
fn placed(name: &str, [l, r]: [f64; 2], wide: f64, turn: f64) -> Outline {
    let p = [param("l", l, wide), param("r", r, wide)];
    let (x, y) = (param("x", 0.2, wide), param("y", -0.3, wide));
    let moved = |q: Point2<Lane>| Point2::new(q.x + x, q.y + y);
    (turned(outline(name, &p), turn).into_iter())
        .map(|(q, segment)| match segment {
            Segment::Arc(a) => {
                let centre = moved(a.centre);
                (moved(q), Segment::Arc(Arc2 { centre, ..a }))
            }
            other => (moved(q), other),
        })
        .collect()
}

/// **A turned outline of lines is cleared over a box wide for its sides**: two of its
/// sides that stand beside each other, and two that share a corner, by which side of the
/// one the other's ends are on.
///
/// Red where that is not asked: the length of the offset between two turned sides is as
/// wide as the sketch's place and its sizes together.
#[test]
fn turned_sides_known_to_a_wide_box_are_cleared() {
    let band = band();
    for (name, sizes, wide, turn) in [
        ("rectangle", [0.2298, 0.0587], 0.024, 0.4),
        ("L", [1.003_055, 0.411_104], 0.1, 1.008_387),
        ("L", [1.343_836, 0.576_77], 0.1, 0.782_881),
    ] {
        let left = in_session(|| uncleared(&placed(name, sizes, wide, turn), band));
        assert!(left.is_empty(), "{name} {sizes:?} ±{wide}: {left:?}");
    }
}

/// **No outline that `seg` clears over a box is left open by the reader**, turned or along
/// the axes, its place known as its sizes are. What the draws come to is printed by the
/// outline and the width: how many were drawn, and how many each cleared, which
/// `CAD_FUZZ_EFFORT` makes a table of.
///
/// None that is turned and known to a tenth of a metre is held to it at a zero finer than
/// 1e-9, where a rounding of the turn's cosine over that box is past the escalation.
#[test]
fn an_outline_that_seg_clears_over_a_box_is_cleared() {
    let band = band();
    let mut rng = fuzz::start("boxed-outline");
    let names = [
        "rectangle",
        "L",
        "slot",
        "D",
        "plate with a round bump",
        "oval",
    ];
    let mut drawn = std::collections::BTreeMap::new();
    for _ in 0..fuzz::scaled(10) {
        for name in names {
            for wide in [1e-3, 0.01, 0.1] {
                let (l, r) = (rng.range(1.0, 2.0), rng.range(0.25, 0.8));
                let turn = [0.0, rng.range(0.0, PI)][rng.below(2)];
                let (by_seg, by_reader) = in_session(|| {
                    let path = placed(name, [l, r], wide, turn);
                    let (loops, n) = ([segments(&path, band)], path.len());
                    let lowered = Lowered::of(&loops);
                    let pairs = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j)));
                    let by_seg = pairs.clone().all(|(i, j)| {
                        let met = meeting(&lowered, [(0, i), (0, j)], &shared(i, j, n), band);
                        matches!(met, Ok(Meeting::Clear))
                    });
                    (by_seg, uncleared(&path, band).is_empty())
                });
                let [all, seg, reader] = drawn
                    .entry((name, format!("±{wide}")))
                    .or_insert([0usize; 3]);
                *all += 1;
                *seg += usize::from(by_seg);
                *reader += usize::from(by_reader);
                let past_it = wide == 0.1 && turn != 0.0 && band.zero() < 1e-9;
                assert!(
                    by_reader || !by_seg || past_it,
                    "{name} of {l} and {r} to ±{wide}, turned {turn}: {}",
                    fuzz::replay()
                );
            }
        }
    }
    eprintln!("boxed-outline: drawn, cleared by seg, by the reader: {drawn:#?}");
}

/// **Only a pair found clear drops what it left open** (`crate::meeting::read`). A leg
/// that slides until it may stand on another line is refused, and its reading stays for a
/// narrower box to settle. A line that crosses an arc once, and whose end may stand on the
/// arc past that, is a crossing with the second reading open beside it.
///
/// Red where a refusal's open readings are dropped, and where a meeting's are.
#[test]
fn a_pair_that_is_not_clear_keeps_what_it_left_open() {
    let band = band();
    in_session(|| {
        let k = Lane::from_f64;
        let read_with = |one: Seg<Lane>, two: Seg<Lane>| {
            let bracket = Bracket::open();
            let met = Lowered::of(&[vec![one, two]])
                .spans([(0, 0), (0, 1)])
                .and_then(|two| read(two, &[], band));
            (met, bracket.finish().escalations.len())
        };
        let line = |a: (Lane, Lane), b: (Lane, Lane)| {
            let at = |p: (Lane, Lane)| Point2::new(p.0, p.1);
            built(at(a), at(b), Segment::Line, band).unwrap()
        };
        let floor = line((k(0.0), k(0.0)), (k(3.0), k(0.0)));
        let s = param("s", 0.0, 0.1);
        let (met, open) = read_with(floor, line((k(1.0), k(1.0)), (k(1.0), k(0.05) + s)));
        assert!(met.is_err() && open > 0, "{met:?}, {open} open");
        let half = Segment::Arc(Arc2 {
            centre: Point2::new(k(0.0), k(0.0)),
            radius: k(1.0),
            sweep: k(PI),
        });
        let half = built(
            Point2::new(k(1.0), k(0.0)),
            Point2::new(k(-1.0), k(0.0)),
            half,
            band,
        )
        .unwrap();
        let through = line((k(-2.0), k(0.6)), (k(0.8) + s, k(0.6)));
        let (met, open) = read_with(half, through);
        assert!(
            matches!(met, Ok(Meeting::Crossing)) && open > 0,
            "{met:?}, {open} open"
        );
    });
}

/// REVIEW PROBE (j7): turned L's of the reviewer's sizes, wider ranges than the table's,
/// by `seg` and by the reader. It prints and asserts nothing. `CAD_J7_MUTANT=6` is the
/// reader that does not ask the sides.
#[test]
fn j7_turned_ls_of_the_reviewers() {
    let band = band();
    let mut rng = fuzz::start("j7 turned L's");
    let mut drawn = std::collections::BTreeMap::new();
    let mut lost = Vec::new();
    for _ in 0..fuzz::scaled(120) {
        for (label, wide, big, small) in [
            ("wide L ±0.1", 0.1, (0.8, 3.0), (0.25, 1.2)),
            ("strip L ±0.1", 0.1, (1.0, 3.0), (0.21, 0.3)),
            ("small L ±0.024", 0.024, (0.2, 0.4), (0.05, 0.16)),
        ] {
            let (l, r) = (rng.range(big.0, big.1), rng.range(small.0, small.1));
            let turn = rng.range(0.0, 2.0 * PI);
            let (by_seg, by_reader) = in_session(|| {
                let path = placed("L", [l, r], wide, turn);
                let (loops, n) = ([segments(&path, band)], path.len());
                let lowered = Lowered::of(&loops);
                let pairs = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j)));
                let by_seg = pairs.clone().all(|(i, j)| {
                    let met = meeting(&lowered, [(0, i), (0, j)], &shared(i, j, n), band);
                    matches!(met, Ok(Meeting::Clear))
                });
                (by_seg, uncleared(&path, band).is_empty())
            });
            let [all, seg, reader, both] = drawn.entry(label).or_insert([0usize; 4]);
            *all += 1;
            *seg += usize::from(by_seg);
            *reader += usize::from(by_reader);
            *both += usize::from(by_seg && !by_reader);
            if by_seg && !by_reader && lost.len() < 5 {
                lost.push((label, l, r, turn));
            }
        }
    }
    println!("j7 turned L's: drawn, cleared by seg, by the reader, by seg and not the reader: {drawn:#?}");
    println!("lost: {lost:?}");
}
