//! **What a proof of the walk says over a box, against members of it**: the two
//! one-sided proofs behind a found meeting's ring ([`strayed`],
//! [`polish::Along::members`]), each beside a truth of its own, and
//! [`meet`] where the ring is asked.
//!
//! Both proofs are asked by [`OneSided::prunes`](geom_core::k_stats::OneSided::prunes):
//! a box that shows one goes the short way, and a box that does not goes the long
//! way with nothing said, though some of its members show it. That is right only
//! where what a box shows is so at every member, which is what is drawn here.
//! The walk's own answer cannot show it: beside a meeting the pieces' `Clear`
//! readings lie in the band, and are on the record, so no box of the walk
//! there answers with none left open.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, Ellipse, Frame, NurbsCurve3, StoresFoot};
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::members::{Tally, band, trial};
use geom_core::{Interval, Point3, Size, Tol, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

use super::{Piece, Read, strayed};
use crate::curve_pair::{Hit, Span, SpanEnd, meet, polish};

fn eps() -> f64 {
    Tol::witness().eps()
}

fn sign(rng: &mut Rng) -> f64 {
    [1.0, -1.0][rng.below(2)]
}

/// The `x` axis against a polyline of short legs, a pair on the two, and the
/// piece of each that it is to stand for. One coordinate of one corner moves.
#[derive(Debug)]
struct Legs {
    /// Each corner, and the parameter that the polyline reaches it at.
    corners: Vec<(f64, [f64; 2])>,
    /// The corner that moves, and which of its coordinates.
    moves: (usize, usize),
    /// The pair's parameter on each: the axis' is a length.
    pair: (f64, f64),
    /// The axis' piece, and where the polyline's starts: it runs to the end.
    pieces: ((f64, f64), f64),
}

impl Legs {
    /// Legs of half a zero to two hundred, whose corners stand on the axis, within
    /// the zero of it, just past that, in the band's gap or clear: the first proof
    /// has room for nine zeros, and the second turns at the zero.
    fn drawn(rng: &mut Rng) -> Self {
        let zero = eps();
        let leg = |rng: &mut Rng| rng.log_uniform(0.5, 200.0) * zero;
        let near =
            |rng: &mut Rng| sign(rng) * [0.0, 0.3, 0.95, 1.05, 5.0, 30.0][rng.below(6)] * zero;
        let mut corners = vec![(0.0, [0.0, near(rng)])];
        let legs = 2 + rng.below(2);
        for k in 0..legs {
            let (at, from) = corners[k];
            let high = rng.below(2) == 1;
            let height = if high {
                sign(rng) * leg(rng)
            } else {
                near(rng)
            };
            let to = [from[0] + leg(rng), height];
            let long = (to[0] - from[0]).hypot(to[1] - from[1]) / zero;
            corners.push((at + long * rng.log_uniform(0.5, 2.0), to));
        }
        let from = [0.0, corners[1 + rng.below(legs - 1)].0][rng.below(2)];
        let at = [0.0, 0.0, rng.range(0.0, corners[legs].0)][rng.below(3)];
        let far = corners[legs].1[0];
        let axis = (rng.range(-1.0, 0.5) * far, rng.range(0.9, 1.5) * far);
        let mut drawn = Self {
            corners,
            moves: (rng.below(legs + 1), rng.below(2)),
            pair: (0.0, at),
            pieces: (axis, from),
        };
        drawn.pair.0 = drawn.point(at, 0.0)[0];
        drawn
    }

    fn end(&self) -> f64 {
        self.corners[self.corners.len() - 1].0
    }

    /// The member `p`'s polyline at `t`.
    fn point(&self, t: f64, p: f64) -> [f64; 2] {
        let leg = (0..self.corners.len() - 1).rfind(|&k| self.corners[k].0 <= t);
        let k = leg.unwrap_or(0);
        let corner = |k: usize| {
            let (reached, mut at) = self.corners[k];
            if self.moves.0 == k {
                at[self.moves.1] += p;
            }
            (reached, at)
        };
        let ((t0, from), (t1, to)) = (corner(k), corner(k + 1));
        let u = (t - t0) / (t1 - t0);
        [0, 1].map(|c| from[c] + (to[c] - from[c]) * u)
    }

    /// Whether the pair is shown to stand for what its pieces hold.
    fn shown<T: StoresFoot>(&self, p: T) -> bool {
        let (k, zero) = (T::from_f64, T::zero());
        let corner = |(i, (_, at)): (usize, &(f64, [f64; 2]))| {
            let [x, y] = [0, 1].map(|c| {
                let moved = if self.moves == (i, c) { p } else { zero };
                k(at[c]) + moved
            });
            Point3::new(x, y, zero)
        };
        let net: Vec<_> = self.corners.iter().enumerate().map(corner).collect();
        let mut knots = vec![0.0];
        knots.extend(self.corners.iter().map(|c| c.0));
        knots.push(self.end());
        let knots = KnotVector::clamped(knots, 1).unwrap();
        let knots = Knots::<f64>::from(knots).fixture_at(T::from_f64);
        let weights = vec![T::one(); net.len()];
        let bent = NurbsCurve3::new(knots, net, weights).unwrap();
        let bent = Curve3::Nurbs(Arc::new(bent));
        let axis = Curve3::line(Point3::origin(), UnitVec3::exact_x());
        let (axis, bent) = (
            Span::new(&axis, (k(-1.0), k(1.0))),
            Span::new(&bent, (zero, k(self.end()))),
        );
        let piece = |(a, b): (f64, f64)| Piece {
            a: k(a),
            b: k(b),
            depth: 0,
        };
        let (own, other) = (Read::of(&axis), Read::of(&bent));
        strayed(
            (&own, piece(self.pieces.0), k(self.pair.0)),
            (&other, piece((self.pieces.1, self.end())), k(self.pair.1)),
            band(Tol::witness()),
        )
        .is_none()
    }

    /// **Whether it does, at the member `p`, by looking**: from the pair to each
    /// place where the pieces are within the zero, some run of both parameters keeps
    /// the two points within the band's far edge. The axis' point is free to follow the
    /// polyline's, so one does just where the polyline stays that near the axis on the
    /// way, which its corners there say.
    fn stands(&self, p: f64) -> bool {
        let band = band(Tol::witness());
        let ((lo, hi), from) = self.pieces;
        let (s0, t0) = self.pair;
        let apart = |s: f64, t: f64| {
            let q = self.point(t, p);
            (q[0] - s).hypot(q[1])
        };
        let near = |t: f64| self.point(t, p)[1].abs() <= band.escalate();
        let joined = |t: f64| {
            let way = t0.min(t)..=t0.max(t);
            let corners = self.corners.iter().map(|c| c.0);
            near(t) && corners.filter(|c| way.contains(c)).all(near)
        };
        let even = (0..=60).map(|i| from + (self.end() - from) * f64::from(i) / 60.0);
        let corners = self.corners.iter().map(|c| c.0).filter(|&t| t >= from);
        even.chain(corners).all(|t| {
            let s = self.point(t, p)[0].clamp(lo, hi);
            apart(s, t) > band.zero() || (apart(s0, t0) <= band.escalate() && joined(t))
        })
    }
}

/// **A pair shown over a box to stand for its pieces does at every member**, and
/// the box says nothing on the record either way ([`strayed`]). Red where a proof
/// that a box leaves undecided is taken as shown: about half of the boxes then
/// hold a member with a meeting that no run joins to the pair.
#[test]
fn a_pair_that_stands_for_its_pieces_over_a_box_does_at_every_member() {
    let mut rng = fuzz::start("a strayed pair over a box");
    let mut tally = Tally::default();
    let mut parted = 0;
    let boxes = fuzz::scaled(1_000);
    for _ in 0..boxes {
        let legs = Legs::drawn(&mut rng);
        let half = [0.1, 0.6, 3.0, 10.0][rng.below(4)] * eps();
        let shown = legs.shown(Interval::from_bounds(-half, half));
        let some = [-1.0, -0.5, 0.0, 0.5, 1.0]
            .iter()
            .any(|k| legs.shown(k * half));
        parted += usize::from(!shown && some);
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| legs.shown(p).then_some(()),
            |p| legs.stands(p).then_some(()),
            || format!("{legs:?} ±{half:e}, {}", fuzz::replay()),
        );
    }
    tally.holds("a strayed pair", boxes / 20);
    assert!(
        parted > boxes / 20,
        "boxes that the proof turns in: {parted}"
    );
}

/// The `x` axis, `by` and the box's `p` up, against a circle of radius `r` that
/// leaves the origin at the angle `lean`.
struct Leaning {
    lean: f64,
    r: f64,
    by: f64,
}

impl Leaning {
    /// How far a member's closest pair can lie from the pair at the origin
    /// ([`polish::Along::members`]), over the span that the walk asks about.
    fn bound<T: StoresFoot>(&self, p: T) -> T {
        let (k, zero) = (T::from_f64, T::zero());
        let up = k(self.by) + p;
        let (sin, cos) = self.lean.sin_cos();
        let along = polish::Along::two_sided(
            (Point3::new(zero, up, zero), Vec3::new(T::one(), zero, zero)),
            (Point3::origin(), Vec3::new(k(cos), k(sin), zero)),
        );
        let escalate = band(Tol::witness()).escalate_width().at::<T>();
        let span = k(4.0) * along.excess(escalate) / along.sine();
        along.members(up.abs(), polish::Turns::smooth(k(1.0 / self.r)), span)
    }

    /// How far the member `p`'s does, along the two together: where the circle
    /// crosses the line, or its lowest point where it passes above.
    ///
    /// The circle rises by `2r·(x² − s²)` as it turns to `x` from `s`, each the
    /// sine of half its angle, and the half turn between them has the sine
    /// `(x² − s²)/(x·√(1 − s²) + s·√(1 − x²))`: no two numbers near one another
    /// are subtracted, as cosines near one would be.
    fn far(&self, p: f64) -> f64 {
        let s = (self.lean / 2.0).sin();
        let gained = ((self.by + p) / (2.0 * self.r)).max(-s * s);
        let x = (s * s + gained).max(0.0).sqrt();
        let half = (gained / (x * (1.0 - s * s).sqrt() + s * (1.0 - x * x).sqrt())).asin();
        let along = 2.0 * self.r * (self.lean + half).cos() * half.sin();
        along.hypot(2.0 * self.r * half)
    }
}

/// **How far a member's closest pair can lie, read over a box, is as far as any
/// member's does lie** ([`polish::Along::members`]). Red where a pair that it
/// bounds nothing for is charged nothing: four boxes in ten then hold a member
/// whose crossing is farther off.
#[test]
fn no_members_closest_pair_lies_farther_than_the_box_bounds() {
    let mut rng = fuzz::start("a member's closest pair over a box");
    let mut tally = Tally::default();
    let mut tightest = 0.0_f64;
    let boxes = fuzz::scaled(6_000);
    for _ in 0..boxes {
        let pose = Leaning {
            lean: rng.log_uniform(1e-5, 0.5),
            r: rng.log_uniform(1e-3, 10.0),
            by: sign(&mut rng) * [0.0, 0.3, 0.9][rng.below(3)] * eps(),
        };
        let half = rng.log_uniform(0.01, 3.0) * eps();
        let bound = pose.bound(Interval::from_bounds(-half, half)).hi();
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| pose.bound(p).hi().is_finite().then_some(()),
            |p| (pose.far(p) <= bound * (1.0 + 1e-9)).then_some(()),
            || {
                let Leaning { lean, r, by } = pose;
                format!("{lean:e} {r:e} {by:e} ±{half:e}, {}", fuzz::replay())
            },
        );
        if bound.is_finite() {
            tightest = tightest.max(pose.far(half).max(pose.far(-half)) / bound);
        }
    }
    // At a wide zero the shallowest leans have no bound at most members.
    tally.holds("a member's closest pair", boxes / 4);
    assert!(tightest > 0.9, "the bound is no slacker: {tightest}");
}

/// A line that ends on an ellipse, or beside it, at a shallow angle.
#[derive(Debug)]
struct OnEllipse {
    axes: (f64, f64),
    foot: f64,
    turn: f64,
    tilt: f64,
    /// The foot's height off the ellipse, and where the line starts past it.
    off: (f64, f64),
    arc: (f64, f64),
    long: f64,
    /// What moves: the foot, across or up, or the line's own start.
    moves: usize,
    line_first: bool,
}

impl OnEllipse {
    fn drawn(rng: &mut Rng) -> Self {
        let major = rng.log_uniform(0.03, 3.0);
        let foot = rng.range(-3.0, 3.0);
        let slight = |rng: &mut Rng, least: f64| sign(rng) * rng.log_uniform(least, 0.1);
        let part = |rng: &mut Rng, most: f64| sign(rng) * rng.log_uniform(0.02, most) * eps();
        Self {
            axes: (major, major * rng.log_uniform(3e-3, 1.0)),
            foot,
            turn: slight(rng, 1e-4),
            tilt: [0.0, slight(rng, 1e-5)][rng.below(2)],
            off: (
                [0.0, part(rng, 1.0)][rng.below(2)],
                [0.0, 0.0, part(rng, 60.0)][rng.below(3)],
            ),
            arc: (foot - rng.range(0.1, 1.2), foot + rng.range(0.1, 1.2)),
            long: major * rng.range(0.1, 0.8),
            moves: rng.below(3),
            line_first: rng.below(2) == 1,
        }
    }

    /// Where each meeting sits on either span: at an end, or inside.
    fn read<T: StoresFoot>(&self, p: T) -> Option<Vec<[Option<SpanEnd>; 2]>> {
        let (k, zero) = (T::from_f64, T::zero());
        let moved = |which: usize| if self.moves == which { p } else { zero };
        let size = |x: f64| Size::fixture(k(x));
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let round = Ellipse::new(frame, size(self.axes.0), size(self.axes.1));
        let round = Curve3::Ellipse(round);
        let (sin, cos) = self.foot.sin_cos();
        let tangent = [-self.axes.0 * sin, self.axes.1 * cos];
        let [tx, ty] = tangent.map(|c| c / tangent[0].hypot(tangent[1]));
        let ((s, c), (up, flat)) = (self.turn.sin_cos(), self.tilt.sin_cos());
        let lean = Vec3::new((tx * c - ty * s) * flat, (tx * s + ty * c) * flat, up);
        let foot = Point3::new(
            k(self.axes.0 * cos - ty * self.off.0) + moved(0),
            k(self.axes.1 * sin + tx * self.off.0) + moved(1),
            zero,
        );
        let line = Curve3::line(foot, UnitVec3::along(lean.map(k)));
        let round = Span::new(&round, (k(self.arc.0), k(self.arc.1)));
        let line = Span::new(&line, (k(self.off.1) + moved(2), k(self.long)));
        let (a, b) = if self.line_first {
            (&line, &round)
        } else {
            (&round, &line)
        };
        let met = meet(a, b, band(Tol::witness())).ok()?;
        let sits = |hit: &Hit<T>| match hit {
            Hit::End(end) => Some(*end),
            Hit::On { .. } => None,
        };
        let each = met.points.iter().map(|m| [sits(&m.on_a), sits(&m.on_b)]);
        Some(each.collect())
    }
}

/// **A line that ends on an ellipse is answered over a box as at every member**,
/// each meeting in its place, and no member refuses. Red with a box's pair not
/// charged for how far a member's can lie: one box in some forty then answers
/// over a member that refuses.
#[test]
fn a_box_about_a_line_that_ends_on_an_ellipse_answers_for_every_member() {
    let mut rng = fuzz::start("a line that ends on an ellipse over a box");
    let mut tally = Tally::default();
    let boxes = fuzz::scaled(600);
    for _ in 0..boxes {
        let pose = OnEllipse::drawn(&mut rng);
        let half = rng.log_uniform(1e-3, 30.0) * eps();
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| pose.read(p),
            |p| pose.read(p),
            || format!("{pose:?} ±{half:e}, {}", fuzz::replay()),
        );
    }
    tally.answers_alike("a line that ends on an ellipse", boxes / 6);
}
