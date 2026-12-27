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

use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Decide, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules,
    Tol, UnitVec2,
};
use test_utils::fuzz;

use crate::Segment;
use crate::meeting::read;
use crate::plane_differential::stored_apart;
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::validate::Meeting;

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

/// The segment, its checks decided, and as its construction's own where a box leaves
/// them open (an ellipse arc's landing, past a narrow one).
fn built<T: Decide>(a: Point2<T>, b: Point2<T>, segment: Segment<T>, band: Band) -> Option<Seg<T>> {
    [Consistency::Decide, Consistency::ByConstruction]
        .into_iter()
        .find_map(|checks| build_seg(a, b, segment, checks, band).ok())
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
    fn seg<T: Decide>(self, v: Point2<T>, size: T, stops: bool, band: Band) -> Option<Seg<T>> {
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
        built(a, b, segment, band)
    }
}

/// **The farthest crossing of `other` with `arc`, of these sizes, past a lobe deeper
/// than `most`**, in metres from the vertex, and zero where there is none. Read by
/// walking `other` out from the vertex.
fn farthest(arc: Leg, other: Leg, sizes: [f64; 2], stops: bool, (zero, most): (f64, f64)) -> f64 {
    let from = [arc.run(stops, zero), other.run(!stops, zero)];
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
///   from the vertex;
/// - **sharp**, down to a thousandth of a radian between the two, where ends that stand
///   past each other cross far down the legs;
/// - any.
///
/// Red where the reader takes both roots of a line for the joint wherever one is, and
/// where an arc's certificate is not summed into how far two carriers' ends overlap.
#[test]
fn a_joint_cleared_over_a_box_crosses_nowhere_else_at_any_member() {
    let (cleared, crossed) = judged(fuzz::scaled(150), |ellipses| !ellipses);
    if fuzz::scaled(150) >= 150 {
        let wide: usize = cleared.iter().map(|[_, wide]| wide).sum();
        assert!(
            wide > 10
                && cleared.iter().all(|[narrow, _]| *narrow > 0)
                && crossed.iter().all(|&n| n > 0),
            "premise: joints are cleared over a wide box, and each kind of turn is cleared and \
             crossed: {cleared:?}, {crossed:?}"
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
    let mut left = draws;
    while left > 0 {
        let kind = rng.below(3);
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
            // A smooth joint's roots are the joint's by the numbers alone, so there the
            // arc is stored where it is.
            let none = (0.0, 0.0);
            let (far, near) = if kind == 0 { (none, none) } else { (far, near) };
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
        left -= 1;
        let stops = rng.below(2) == 0;
        let swapped = rng.below(2) == 0;
        let clear = in_session(|| {
            let v = Point2::new(param("x", 0.3, wide), param("y", -0.2, wide));
            let arc = arc.seg(v, param("size", size, wide), stops, band)?;
            let other = other.seg(v, param("long", long, wide), !stops, band)?;
            let ends = if stops == swapped {
                SharedEnds::StartToEnd
            } else {
                SharedEnds::EndToStart
            };
            let met = if swapped {
                read(&other, &arc, &[ends], band)
            } else {
                read(&arc, &other, &[ends], band)
            };
            Some(matches!(met, Ok(Meeting::Clear)))
        });
        let Some(clear) = clear else { continue };
        let mut members = vec![
            (0.0, 0.0),
            (1.0, 1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ];
        members.extend((0..4).map(|_| (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))));
        let past = members
            .into_iter()
            .map(|(x, y)| {
                let sizes = [size + x * wide, long + y * wide];
                let stored = stored_apart(sizes, 0.4 + 2.0 * wide);
                farthest(arc, other, sizes, stops, (zero, zero + stored))
            })
            .fold(0.0, f64::max);
        let crosses = past > escalation;
        assert!(
            !(clear && crosses),
            "cleared, and crosses {past:e} m from the vertex: {arc:?} of {size:e} and {other:?} \
             of {long:e} to ±{wide:e}, the first {} there, swapped {swapped} — {}",
            if stops { "stops" } else { "starts" },
            fuzz::replay()
        );
        crossed[kind] += usize::from(crosses);
        cleared[kind][usize::from(wide > escalation)] += usize::from(clear);
    }
    eprintln!(
        "boxed-joint: cleared {cleared:?} (over no box or a narrow one, over a wide one), \
         crossed {crossed:?}"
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

/// How the pairs of `path` that are not cleared are, by their numbers.
fn uncleared(path: &Outline, band: Band) -> Vec<String> {
    let n = path.len();
    let segs: Vec<Seg<Lane>> = (0..n)
        .map(|i| {
            let ((a, segment), (b, _)) = (path[i], path[(i + 1) % n]);
            built(a, b, segment, band).unwrap_or_else(|| panic!("segment {i} is none"))
        })
        .collect();
    let mut left = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let mut ends = Vec::new();
            if j == i + 1 {
                ends.push(SharedEnds::EndToStart);
            }
            if (j + 1) % n == i {
                ends.push(SharedEnds::StartToEnd);
            }
            match read(&segs[i], &segs[j], &ends, band) {
                Ok(Meeting::Clear) => {}
                other => left.push(format!("{i} and {j}: {other:?}")),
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
/// where a direction along an axis is read as a vector over its length, or the two legs'
/// parting line moves with the box (the plate at ±0.1), and where two spans' nets are
/// stated from the origin (the D of the small radius).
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

#[test]
fn zz_boxed_time() {
    use std::time::Instant; use std::hint::black_box;
    fn best(mut f: impl FnMut()) -> f64 { (0..5).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1e6 }).fold(f64::INFINITY, f64::min) }
    let band = band();
    let nine = |p: &[Lane]| -> Outline { (0..9).map(|i| { let a = std::f64::consts::TAU * i as f64 / 9.0 + 0.1; let k = Lane::from_f64; (Point2::new(p[0] * k(a.cos()), p[1] * k(a.sin())), Segment::Line) }).collect() };
    let sixty = |p: &[Lane]| -> Outline { (0..60).map(|i| { let a = std::f64::consts::TAU * i as f64 / 60.0 + 0.1; let k = Lane::from_f64; (Point2::new(p[0] * k(a.cos()), p[1] * k(a.sin())), Segment::Line) }).collect() };
    for name in ["nine", "sixty", "slot", "D", "plate with a round bump", "oval"] {
        for (turn, wide) in [(0.0, 0.0), (0.0, 1e-3), (0.0, 1e-2), (0.4, 1e-3), (0.4, 1e-2)] {
            in_session(|| {
                let path = |w: f64| { let p = [param("l", 1.4, w), param("r", 0.6, w)]; turned(match name { "nine" => nine(&p), "sixty" => sixty(&p), _ => outline(name, &p) }, turn) };
                let made = |w| crate::Profile::new(crate::SketchPlane::<Lane>::xy(), vec![crate::ProfileLoop::from_chain(path(w))]);
                let (point, boxed) = (made(0.0), made(wide));
                let tol = Tol::witness();
                let Ok((_, structure)) = point.validate_recording(tol) else { println!("{name} no record"); return };
                let ok = boxed.validate_guided(tol, &structure).is_ok();
                let whole = best(|| { black_box(boxed.validate_guided(tol, &structure).is_ok()); });
                let path = path(wide); let n = path.len();
                let segs: Vec<Seg<Lane>> = (0..n).map(|i| built(path[i].0, path[(i + 1) % n].0, path[i].1, band).unwrap()).collect();
                let mut joints = vec![]; let mut far = vec![];
                for i in 0..n { for j in i + 1..n { let e = crate::validate::shared_ends(n, i, j); if e.is_empty() { far.push((i, j, e)) } else { joints.push((i, j, e)) } } }
                let pass = |set: &Vec<(usize, usize, &'static [SharedEnds])>, reader: bool| best(|| for &(i, j, e) in set { if reader { black_box(read(&segs[i], &segs[j], e, band).is_ok()); } else { black_box(crate::validate::meeting((&segs[i], &segs[j]), e, band).is_ok()); } });
                let place: Vec<_> = segs.iter().map(|s| crate::meeting::zz_region(s)).collect();
                let regions = best(|| for s in &segs { black_box(crate::meeting::zz_region(s)); });
                let spans = best(|| for s in &segs { black_box(crate::meeting::zz_span(s)); });
                let left: Vec<_> = far.iter().copied().filter(|&(i, j, _)| !place[i].parts_from(&place[j], band)).collect();
                let (sj, sf, rj, rl) = (pass(&joints, false), pass(&far, false), pass(&joints, true), pass(&left, true));
                println!("{name:24} turn {turn} wide {wide:<6} ok {ok} | whole guided validate {whole:.0} | pairs by seg {:.0} (joints {sj:.0}) | switched {:.0} = regions {regions:.0} joints[{}] {rj:.0} left[{}] {rl:.0} | spans alone {spans:.0} | validate x{:.2}", sj + sf, regions + rj + rl, joints.len(), left.len(), (whole - sj - sf + regions + rj + rl) / whole);
            });
        }
    }
}

#[test]
fn zz_split() {
    use std::time::Instant; use std::hint::black_box;
    fn best(mut f: impl FnMut()) -> f64 { (0..7).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1e6 }).fold(f64::INFINITY, f64::min) }
    let band = band();
    for name in ["slot", "D", "plate with a round bump", "oval"] { for (turn, wide) in [(0.0, 1e-3), (0.4, 1e-3)] { in_session(|| {
        let p = [param("l", 1.4, wide), param("r", 0.6, wide)];
        let path = turned(outline(name, &p), turn); let n = path.len();
        let segs: Vec<Seg<Lane>> = (0..n).map(|i| built(path[i].0, path[(i + 1) % n].0, path[i].1, band).unwrap()).collect();
        for i in 0..n { let j = (i + 1) % n; let (i, j) = (i.min(j), i.max(j));
            let e = crate::validate::shared_ends(n, i, j);
            let v: Vec<_> = e.iter().map(crate::meeting::zz_vertex).collect();
            let (a, b) = (crate::meeting::zz_span(&segs[i]), crate::meeting::zz_span(&segs[j]));
            let spans = best(|| { black_box((crate::meeting::zz_span(&segs[i]), crate::meeting::zz_span(&segs[j]))); });
            let pair = geom_brep::curve_pair::InOnePlane::in_sketch(a, b).sharing(&v, band);
            let (carriers, parted) = (best(|| { black_box(pair.zz_carriers(band)); }), best(|| { black_box(pair.zz_parted(band)); }));
            let meet = best(|| { black_box(pair.meet(band).is_ok()); });
            println!("{name:24} turn {turn} pair {i},{j} arcs {} | spans {spans:.0} carriers {carriers:.0} ok {} | parted {parted:.0} says {} | meet {meet:.0}", usize::from(!matches!(path[i].1, Segment::Line)) + usize::from(!matches!(path[j].1, Segment::Line)), pair.zz_carriers(band), pair.zz_parted(band));
        }
    }); } }
}
