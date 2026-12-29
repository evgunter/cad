//! **The door over flat faces whose boundaries hold arcs, against a
//! reference of its own.**
//!
//! A face here is a drawing in `f64`: outlines of segments and of arcs of
//! circles and ellipses. The door reads it lifted to its scalar. The
//! reference reads the drawing by scan lines, each line's crossings with an
//! arc solved from the arc's own numbers, and sums what two faces share
//! along them, close about every height where a sliver can start. It uses
//! nothing of the door's.
//!
//! An answer is **wrong** where the door says that two faces share an area
//! and they share none, or none wider than the band's zero, or where it
//! says that they share none and they share a piece twice that wide (the
//! reference reads a piece's width from above, by up to that much).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use geom::{Circle, Curve3, Ellipse, Frame};
use geom_brep::curve_pair::Span;
use geom_core::{Interval, Point3, RigidMotion, Size, Tol, UnitVec2};
use test_utils::fuzz::{self, Rng};

use super::*;

/// An arc `c + ra·cos t·u + rb·sin t·v`, `u` at the angle `tilt`, over
/// `t0 < t1`.
#[derive(Clone, Copy, Debug)]
struct Arc {
    c: [f64; 2],
    tilt: f64,
    ra: f64,
    rb: f64,
    span: (f64, f64),
    forward: bool,
}

impl Arc {
    fn at(&self, t: f64) -> [f64; 2] {
        let ((s, c), (st, ct)) = (libm::sincos(self.tilt), libm::sincos(t));
        let (x, y) = (self.ra * ct, self.rb * st);
        [self.c[0] + x * c - y * s, self.c[1] + x * s + y * c]
    }

    fn ends(&self) -> [[f64; 2]; 2] {
        let (a, b) = (self.at(self.span.0), self.at(self.span.1));
        if self.forward { [a, b] } else { [b, a] }
    }

    /// The first coordinates at which it crosses the level `y`.
    fn crossings(&self, y: f64, out: &mut Vec<f64>) {
        let (s, c) = libm::sincos(self.tilt);
        // y − c = ra·s·cos t + rb·c·sin t
        let (p, q) = (self.ra * s, self.rb * c);
        let reach = libm::hypot(p, q);
        let h = (y - self.c[1]) / reach;
        if h.abs() >= 1.0 {
            return;
        }
        let (mid, off) = (libm::atan2(q, p), libm::acos(h));
        for t in [mid - off, mid + off] {
            let turns = libm::ceil((self.span.0 - t) / core::f64::consts::TAU);
            let t = t + turns * core::f64::consts::TAU;
            if t < self.span.1 {
                out.push(self.at(t)[0]);
            }
        }
    }
}

/// One edge from its start: a segment to the next edge's start, or an arc.
#[derive(Clone, Copy, Debug)]
enum Edge {
    Line([f64; 2]),
    Arc(Arc),
}

impl Edge {
    fn from(&self) -> [f64; 2] {
        match self {
            Self::Line(p) => *p,
            Self::Arc(arc) => arc.ends()[0],
        }
    }
}

type Loop = Vec<Edge>;

/// A face drawn: its outer loop, then its holes.
#[derive(Clone, Debug)]
struct Drawn(Vec<Loop>);

impl Drawn {
    fn moved(&self, [dx, dy]: [f64; 2], turn: f64) -> Self {
        let (s, c) = libm::sincos(turn);
        let put = |p: [f64; 2]| [dx + p[0] * c - p[1] * s, dy + p[0] * s + p[1] * c];
        let edge = |e: &Edge| match *e {
            Edge::Line(p) => Edge::Line(put(p)),
            Edge::Arc(arc) => Edge::Arc(Arc {
                c: put(arc.c),
                tilt: arc.tilt + turn,
                ..arc
            }),
        };
        Self(
            self.0
                .iter()
                .map(|l| l.iter().map(edge).collect())
                .collect(),
        )
    }

    /// The spans of the level `y` inside it.
    fn level(&self, y: f64) -> Option<Vec<f64>> {
        let mut xs = Vec::new();
        for l in &self.0 {
            for (i, e) in l.iter().enumerate() {
                match e {
                    Edge::Arc(arc) => arc.crossings(y, &mut xs),
                    Edge::Line(p) => {
                        let q = l[(i + 1) % l.len()].from();
                        if (p[1] > y) != (q[1] > y) {
                            xs.push(p[0] + (y - p[1]) * (q[0] - p[0]) / (q[1] - p[1]));
                        }
                    }
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        xs.len().is_multiple_of(2).then_some(xs)
    }

    fn heights(&self) -> (f64, f64) {
        let mut out = (f64::INFINITY, f64::NEG_INFINITY);
        for e in &self.0[0] {
            let (lo, hi) = match e {
                Edge::Line(p) => (p[1], p[1]),
                Edge::Arc(a) => (a.c[1] - a.ra.max(a.rb), a.c[1] + a.ra.max(a.rb)),
            };
            out = (out.0.min(lo), out.1.max(hi));
        }
        out
    }

    /// Lifted to the door's scalar, moved by `by`.
    // bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
    fn lifted<T: geom_brep::ScalarLanes + Bounds>(&self, by: [T; 2]) -> Vec<Outline<T>> {
        let point = |p: [f64; 2]| Point2::new(T::from_f64(p[0]) + by[0], T::from_f64(p[1]) + by[1]);
        let arc = |arc: &Arc| {
            let (s, c) = libm::sincos(arc.tilt);
            let along = UnitVec2::normalized(Vec2::new(T::from_f64(c), T::from_f64(s)));
            let c = point(arc.c);
            let at = RigidMotion::world()
                .spun_onto(along)
                .with_origin(Point3::new(c.x, c.y, T::zero()));
            let size = |r: f64| Size::new(T::from_f64(r)).unwrap();
            let frame = Frame::of_motion(&at);
            let carrier = if arc.ra == arc.rb {
                Curve3::Circle(Circle::new(frame, size(arc.ra)))
            } else {
                Curve3::Ellipse(Ellipse::new(frame, size(arc.ra), size(arc.rb)))
            };
            let span = (T::from_f64(arc.span.0), T::from_f64(arc.span.1));
            let world = Frame::of_motion(&RigidMotion::world());
            OutlineArc::charted(world, &Span::new(&carrier, span), arc.forward)
                .unwrap()
                .unwrap()
        };
        let outline = |l: &Loop| {
            for (i, e) in l.iter().enumerate() {
                let (p, q) = (e.from(), l[(i + 1) % l.len()].from());
                let long = libm::hypot(p[0] - q[0], p[1] - q[1]);
                let segment = matches!(e, Edge::Line(_));
                assert!(!segment || long > 1e-2, "a segment of no length: {l:?}");
            }
            let arcs: Vec<_> = l
                .iter()
                .map(|e| match e {
                    Edge::Line(_) => None,
                    Edge::Arc(a) => Some(arc(a)),
                })
                .collect();
            let corners = l
                .iter()
                .zip(&arcs)
                .map(|(e, arc)| arc.as_ref().map_or(point(e.from()), |a| a.at(T::zero())))
                .collect();
            Outline::new(corners, arcs)
        };
        self.0.iter().map(outline).collect()
    }
}

/// The widest piece of what two faces share, by the mean width `2A/P`: no
/// piece's is more, `P` being at least twice its height and twice its
/// longest run.
#[derive(Clone, Copy, Debug, Default)]
struct Shares {
    width: f64,
}

impl Drawn {
    /// The heights at which it starts, stops or turns: its corners', and the
    /// top and the foot of every arc's curve.
    fn turns(&self) -> Vec<f64> {
        let mut out = Vec::new();
        for e in self.0.iter().flatten() {
            out.push(e.from()[1]);
            if let Edge::Arc(a) = e {
                let (s, c) = libm::sincos(a.tilt);
                let reach = libm::hypot(a.ra * s, a.rb * c);
                out.extend([a.c[1] - reach, a.c[1] + reach, a.ends()[1][1]]);
            }
        }
        out
    }

    fn arcs(&self) -> impl Iterator<Item = &Arc> {
        self.0.iter().flatten().filter_map(|e| match e {
            Edge::Arc(a) => Some(a),
            Edge::Line(_) => None,
        })
    }

    /// Its segments' ends.
    fn segments(&self) -> impl Iterator<Item = [[f64; 2]; 2]> + '_ {
        self.0.iter().flat_map(|l| {
            (0..l.len()).filter_map(|i| match l[i] {
                Edge::Line(p) => Some([p, l[(i + 1) % l.len()].from()]),
                Edge::Arc(_) => None,
            })
        })
    }
}

/// The heights a sliver of what two faces share can start from: where either
/// turns, and where a circle of one is nearest a circle or a segment of the
/// other, or farthest from it.
fn starts(a: &Drawn, b: &Drawn) -> Vec<f64> {
    let mut out = [a.turns(), b.turns()].concat();
    let mut toward = |arc: &Arc, d: [f64; 2]| {
        let long = libm::hypot(d[0], d[1]);
        if long > 0.0 {
            let rise = arc.ra * d[1] / long;
            out.extend([arc.c[1] - rise, arc.c[1] + rise]);
        }
    };
    for (x, y) in [(a, b), (b, a)] {
        for arc in x.arcs() {
            for other in y.arcs() {
                toward(arc, [other.c[0] - arc.c[0], other.c[1] - arc.c[1]]);
            }
            for [p, q] in y.segments() {
                toward(arc, [q[1] - p[1], p[0] - q[0]]);
            }
        }
    }
    out
}

/// The reference: scan lines over the heights both reach, evenly and ever
/// closer about each height a sliver can start from ([`starts`]), then
/// between those that found something and their neighbours.
fn shares(a: &Drawn, b: &Drawn) -> Shares {
    let ((a0, a1), (b0, b1)) = (a.heights(), b.heights());
    let (lo, hi) = (a0.max(b0), a1.min(b1));
    if lo >= hi {
        return Shares::default();
    }
    // The longest run shared at a height. One at a coordinate's own rounding is none.
    let run = |y: f64| {
        let (Some(xs), Some(zs)) = (a.level(y), b.level(y)) else {
            return 0.0;
        };
        let both = xs.chunks(2).flat_map(|p| zs.chunks(2).map(move |q| (p, q)));
        both.map(|(p, q)| p[1].min(q[1]) - p[0].max(q[0]))
            .filter(|run| *run > 1e-14)
            .fold(0.0, f64::max)
    };
    let mut at: Vec<f64> = (0..200)
        .map(|k| lo + (hi - lo) * (f64::from(k) + 0.5) / 200.0)
        .collect();
    for y in starts(a, b) {
        for k in 0..46 {
            let off = libm::exp2(-f64::from(k));
            at.extend([y - off, y - 0.7 * off, y + 0.7 * off, y + off]);
        }
    }
    at.retain(|y| (lo..hi).contains(y));
    at.sort_by(f64::total_cmp);
    at.dedup();
    let mut read: Vec<(f64, f64)> = at.into_iter().map(|y| (y, run(y))).collect();
    for _ in 0..3 {
        let mut next = Vec::with_capacity(2 * read.len());
        for w in read.windows(2) {
            next.push(w[0]);
            if w[0].1 > 0.0 || w[1].1 > 0.0 {
                let y = 0.5 * (w[0].0 + w[1].0);
                next.push((y, run(y)));
            }
        }
        next.extend(read.last());
        read = next;
    }
    let mut out = Shares::default();
    let (mut area, mut high, mut long) = (0.0, 0.0, 0.0_f64);
    for w in read.windows(2) {
        let ((y0, r0), (y1, r1)) = (w[0], w[1]);
        if r0 > 0.0 || r1 > 0.0 {
            area += 0.5 * (r0 + r1) * (y1 - y0);
            high += y1 - y0;
            long = long.max(r0).max(r1);
            let width = (area / high).min(area / long);
            out.width = out.width.max(width);
        } else {
            (area, high, long) = (0.0, 0.0, 0.0);
        }
    }
    out
}

/// The shapes, each about the origin and a unit or so across.
fn shape(r: &mut Rng, kind: usize) -> Drawn {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    let arc = |c: [f64; 2], r: f64, span: (f64, f64), forward| {
        Edge::Arc(Arc {
            c,
            tilt: 0.0,
            ra: r,
            rb: r,
            span,
            forward,
        })
    };
    let round = |c: [f64; 2], r: f64, from: f64| {
        vec![
            arc(c, r, (from, from + PI), true),
            arc(c, r, (from + PI, from + TAU), true),
        ]
    };
    let (w, h) = (r.range(0.4, 1.5), r.range(0.4, 1.5));
    let rect = |w: f64, h: f64| {
        vec![
            Edge::Line([-w, -h]),
            Edge::Line([w, -h]),
            Edge::Line([w, h]),
            Edge::Line([-w, h]),
        ]
    };
    let from = r.range(0.0, TAU);
    let radius = r.range(0.2, 1.2);
    Drawn(match kind {
        // One corner rounded.
        0 => {
            let f = r.range(0.05, 0.35);
            vec![vec![
                Edge::Line([-w, -h]),
                Edge::Line([w, -h]),
                arc([w - f, h - f], f, (0.0, FRAC_PI_2), true),
                Edge::Line([w - f, h]),
                Edge::Line([-w, h]),
            ]]
        }
        // Every corner rounded.
        1 => {
            let f = r.range(0.05, 0.35);
            let mut l = Vec::new();
            for (k, (x, y)) in [(w, h), (-w, h), (-w, -h), (w, -h)].into_iter().enumerate() {
                let c = [x - f * x.signum(), y - f * y.signum()];
                #[expect(clippy::cast_precision_loss, reason = "k is under four")]
                let t0 = FRAC_PI_2 * k as f64;
                let e = arc(c, f, (t0, t0 + FRAC_PI_2), true);
                let Edge::Arc(a) = e else { unreachable!() };
                l.extend([e, Edge::Line(a.ends()[1])]);
            }
            vec![l]
        }
        2 => vec![round([0.0, 0.0], radius, from)],
        // A disc of one edge, as an extruded circle's end is.
        9 => vec![vec![arc([0.0, 0.0], radius, (from, from + TAU), true)]],
        // A plate with a hole of one edge.
        10 => {
            let hole = 0.9 * w.min(h) * r.range(0.2, 1.0);
            vec![
                rect(w, h),
                vec![arc([0.0, 0.0], hole, (from, from + TAU), true)],
            ]
        }
        // Half a disc, either half.
        3 => {
            let half = arc([0.0, 0.0], radius, (from, from + PI), true);
            let Edge::Arc(a) = half else { unreachable!() };
            vec![vec![half, Edge::Line(a.ends()[1])]]
        }
        // A plate with a round hole.
        4 => vec![
            rect(w, h),
            round([0.0, 0.0], 0.9 * w.min(h) * r.range(0.2, 1.0), from),
        ],
        // An ellipse, and a piece of one off its chord.
        5 | 6 => {
            let (ra, rb) = (radius, radius * r.range(0.3, 0.95));
            let on = |span| {
                Edge::Arc(Arc {
                    c: [0.0, 0.0],
                    tilt: from,
                    ra,
                    rb,
                    span,
                    forward: true,
                })
            };
            if kind == 5 {
                vec![vec![on((0.3, 0.3 + PI)), on((0.3 + PI, 0.3 + TAU))]]
            } else {
                let e = on((0.7, 0.7 + r.range(0.5, 5.0)));
                let Edge::Arc(a) = e else { unreachable!() };
                vec![vec![e, Edge::Line(a.ends()[1])]]
            }
        }
        // A block with a round bite out of its top.
        7 => {
            let f = 0.9 * w.min(h) * r.range(0.3, 1.0);
            vec![vec![
                Edge::Line([-w, -h]),
                Edge::Line([w, -h]),
                Edge::Line([w, h]),
                arc([0.0, h], f, (PI, TAU), false),
                Edge::Line([-f, h]),
                Edge::Line([-w, h]),
            ]]
        }
        // A crescent: two arcs that bulge one way.
        8 => {
            let (d, big) = (radius * r.range(0.2, 0.8), radius);
            let small = libm::hypot(big, d);
            let t = libm::atan2(d, big);
            vec![vec![
                arc([0.0, 0.0], big, (0.0, PI), true),
                arc([0.0, -d], small, (t, PI - t), false),
            ]]
        }
        _ => vec![rect(w, h)],
    })
}

const KINDS: usize = 12;

/// The door on two drawings, its witness rung read on the drawings' own
/// outlines as the bodies' door reads it on the bodies'.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn door<T: geom_brep::ScalarLanes + Bounds>(
    a: &Drawn,
    (b, by): (&Drawn, [T; 2]),
    witness: bool,
    band: Band,
) -> Result<ChartOverlap, ChartRegionError> {
    let zero = [T::zero(), T::zero()];
    let (a, b) = (a.lifted::<T>(zero), b.lifted::<T>(by));
    let uv = |o: &[Outline<T>]| FaceUv {
        outer: o[0].clone(),
        first_row: None,
        rings: o[1..].to_vec(),
        // A drawing runs either way round: the sense is what its order says.
        sense: if o[0].measures().0.middle().unwrap() < 0.0 {
            geom_brep::FaceSense::AGAINST
        } else {
            geom_brep::FaceSense::ALONG
        },
    };
    let (uv_a, uv_b) = (uv(&a), uv(&b));
    let seen = || {
        let inside = |uv: &FaceUv<T>, q: Point2<T>| {
            let at = |o| point_in_outline(o, q, band);
            at(&uv.outer) == Ok(PolyContainment::In)
                && uv.rings.iter().all(|r| at(r) == Ok(PolyContainment::Out))
        };
        let both = |q| inside(&uv_a, q) && inside(&uv_b, q);
        let landmarks = [&uv_a.outer, &uv_b.outer];
        if landmarks
            .iter()
            .any(|o| candidate_points(o).into_iter().any(both))
        {
            return WitnessOutcome::Certified;
        }
        decomposition_witness(&uv_a, &uv_b, |x, y| {
            both(Point2::new(T::from_place(x), T::from_place(y)))
        })
    };
    let witness: Option<&dyn Fn() -> WitnessOutcome> = if witness { Some(&seen) } else { None };
    let one = || InfSpeed::new(T::one());
    let built = |uv| {
        ScaledFace::build(
            FaceKey::default(),
            uv,
            (one(), one()),
            LoopSides::Inside,
            band,
        )
    };
    shared_area(&built(&uv_a)?, &built(&uv_b)?, false, witness, band)
}

#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    area: usize,
    empty: usize,
    refused: usize,
    /// Of the refused, those that share a piece wider than the band.
    unread: usize,
    wrong: usize,
}

impl Tally {
    /// Counts `said` of two faces that share `held` at every one of the
    /// placements asked.
    fn count(
        &mut self,
        said: &Result<ChartOverlap, ChartRegionError>,
        held: &[Shares],
        band: Band,
        what: &dyn core::fmt::Debug,
    ) {
        let wrong = match said {
            Ok(ChartOverlap::PositiveArea) => {
                self.area += 1;
                held.iter().any(|h| h.width < 0.99 * band.zero())
            }
            Ok(ChartOverlap::Empty) => {
                self.empty += 1;
                held.iter().any(|h| h.width > 2.0 * band.zero())
            }
            Err(ChartRegionError::Corrupt) => panic!("no drawing is corrupt: {what:?}"),
            Err(_) => {
                self.refused += 1;
                self.unread += usize::from(held.iter().any(|h| h.width > 2.0 * band.escalate()));
                false
            }
        };
        if wrong {
            self.wrong += 1;
            eprintln!("WRONG {said:?} where they share {held:?}: {what:?}");
        }
    }
}

/// The run's band.
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Two shapes placed at random, the second over some of the first as often
/// as not.
fn placed(r: &mut Rng) -> (Drawn, Drawn, [f64; 2]) {
    let kinds = [r.below(KINDS), r.below(KINDS)];
    let [a, b] = kinds.map(|k| shape(r, k));
    let turn = if r.below(2) == 0 {
        0.0
    } else {
        r.range(0.0, 6.0)
    };
    let by = [r.range(-2.2, 2.2), r.range(-2.2, 2.2)];
    (a, b.moved([0.0, 0.0], turn), by)
}

/// Random pairs, `n` of them, at `T`: asked without the witness, then with it.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn survey<T: geom_brep::ScalarLanes + Bounds>(name: &str, seed: u64, n: usize) -> [Tally; 2] {
    let mut r = fuzz::pinned(name, seed);
    let band = band();
    let mut tally = [Tally::default(); 2];
    for i in 0..n {
        let (a, b, by) = placed(&mut r);
        let held = shares(&a, &b.moved(by, 0.0));
        let by = by.map(T::from_f64);
        for witness in [false, true] {
            let said = door::<T>(&a, (&b, by), witness, band);
            tally[usize::from(witness)].count(&said, &[held], band, &(i, witness, &a, &b, by));
        }
    }
    println!("{name}: {tally:?}");
    tally
}

/// **No answer of the door is wrong of random flat faces with arcs, and with
/// its witness it finds every area that is not thin.** Without it, a face's
/// holes are deducted whole from what the outlines share, and a pair whose
/// area they outweigh is refused. A face that stands inside the other's hole
/// is refused either way: the outlines meet
/// ([`geom_brep::outline_apart`]).
#[test]
fn random_faces_with_arcs_are_read_right() {
    let n = fuzz::scaled(60);
    for [without, with] in [
        survey::<f64>("arc_survey_f64", 0xA2C5, n),
        survey::<Interval>("arc_survey_interval", 0xA2C6, n / 4),
        survey::<geom_core::Sym<f64>>("arc_survey_sym", 0xA2C7, n / 4),
    ] {
        assert_eq!((without.wrong, with.wrong), (0, 0));
        assert!(with.area > 0 && with.empty > 0, "{with:?}");
        assert_eq!(with.unread, 0, "{with:?}");
    }
}

/// A pair that stands on an edge of what the door reads: tangent arcs, one
/// arc shared, two copies, a hole filled; the second moved off by `by`,
/// which is about the band's zero as often as not, or some way past it.
fn on_the_edge(r: &mut Rng, band: Band) -> (Drawn, Drawn, [f64; 2]) {
    use core::f64::consts::{PI, TAU};
    let arc = |c: [f64; 2], r: f64, span: (f64, f64), forward| {
        Edge::Arc(Arc {
            c,
            tilt: 0.0,
            ra: r,
            rb: r,
            span,
            forward,
        })
    };
    let disc = |r: f64, from: f64| {
        vec![
            arc([0.0, 0.0], r, (from, from + PI), true),
            arc([0.0, 0.0], r, (from + PI, from + TAU), true),
        ]
    };
    let block = |w: f64, h: f64| {
        vec![
            Edge::Line([-w, -h]),
            Edge::Line([w, -h]),
            Edge::Line([w, h]),
            Edge::Line([-w, h]),
        ]
    };
    let zero = band.zero();
    let far = match r.below(6) {
        0 => 0.0,
        1..=3 => zero * r.log_uniform(0.1, 30.0),
        4 => zero * r.log_uniform(30.0, 1e4),
        _ => 1e-3,
    };
    let off = if r.below(2) == 0 { far } else { -far };
    let (p, q) = (r.range(0.2, 1.0), r.range(0.2, 1.0));
    let from = r.range(0.0, TAU);
    let toward = r.range(0.0, TAU);
    let along = |d: f64| [d * libm::cos(toward), d * libm::sin(toward)];
    let one = |l: Loop| Drawn(vec![l]);
    match r.below(8) {
        // Two discs, outside each other, and one inside the other.
        0 => (one(disc(p, from)), one(disc(q, 0.4)), along(p + q + off)),
        1 => (
            one(disc(p, from)),
            one(disc(q, 0.4)),
            along((p - q).abs() + off),
        ),
        // A disc at a block's side, clear of the side's ends.
        2 => (one(block(p, 2.0)), one(disc(q, from)), [p + q + off, 0.3]),
        // A disc in a round bite, which half of it fills.
        3 => {
            let bitten = vec![
                Edge::Line([-1.3, -1.4]),
                Edge::Line([1.3, -1.4]),
                Edge::Line([1.3, 0.0]),
                arc([0.0, 0.0], p, (PI, TAU), false),
                Edge::Line([-p, 0.0]),
                Edge::Line([-1.3, 0.0]),
            ];
            (one(bitten), one(disc(p, from)), along(off))
        }
        // A disc and a piece of it.
        4 => {
            let e = arc([0.0, 0.0], p, (from, from + r.range(0.4, 5.0)), true);
            let Edge::Arc(a) = e else { unreachable!() };
            (
                one(disc(p, 0.0)),
                one(vec![e, Edge::Line(a.ends()[1])]),
                along(off),
            )
        }
        // A disc in a hole its own size.
        5 => (
            Drawn(vec![block(1.4, 1.2), disc(p, 0.0)]),
            one(disc(p, from)),
            along(off),
        ),
        // One face twice.
        6 => {
            let kind = r.below(KINDS);
            let a = shape(r, kind);
            (a.clone(), a, along(off))
        }
        // Two shapes side by side, corner or side or arc on each other.
        _ => {
            let kinds = [r.below(KINDS), r.below(KINDS)];
            let [a, b] = kinds.map(|k| shape(r, k));
            let reach = |d: &Drawn, up: f64| {
                (d.0[0].iter()).fold(f64::NEG_INFINITY, |m, e| m.max(up * e.from()[0]))
            };
            let by = [reach(&a, 1.0) + reach(&b, -1.0) + off, r.range(-0.5, 0.5)];
            (a, b, by)
        }
    }
}

/// [`survey`] over [`on_the_edge`], the second face a place or a box of
/// them `wide` across.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn survey_edges<T: geom_brep::ScalarLanes + Bounds>(
    name: &str,
    seed: u64,
    n: usize,
    wide: f64,
    lift: impl Fn(f64, f64) -> T,
) -> Tally {
    let mut r = fuzz::pinned(name, seed);
    let band = band();
    let mut tally = Tally::default();
    for i in 0..n {
        let (a, b, by) = on_the_edge(&mut r, band);
        let members = if wide == 0.0 {
            &[0.0][..]
        } else {
            &[-1.0, 0.0, 1.0]
        };
        let held: Vec<_> = members
            .iter()
            .flat_map(|x| members.iter().map(move |y| [x * wide, y * wide]))
            .map(|d| shares(&a, &b.moved([by[0] + d[0], by[1] + d[1]], 0.0)))
            .collect();
        let at = by.map(|x| lift(x - wide, x + wide));
        for witness in [false, true] {
            let said = door::<T>(&a, (&b, at), witness, band);
            tally.count(&said, &held, band, &(i, witness, &a, &b, by));
        }
    }
    println!("{name}: {tally:?}");
    tally
}

/// **No answer is wrong where two outlines touch, share an arc or part by a
/// few of the band**, at a place or at every member of a box of places, and
/// the door answers one pair in six or more at every scalar, both ways over
/// them all. Red too where it refuses them all.
#[test]
fn faces_at_the_edge_of_touching_are_read_right_or_refused() {
    let n = fuzz::scaled(60);
    let zero = band().zero();
    let boxed = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
    let mut both = (0, 0);
    for tally in [
        survey_edges("arc_edges_f64", 0xA2D5, n, 0.0, |x, _| x),
        survey_edges("arc_edges_sym", 0xA2D6, n / 4, 0.0, |x, _| {
            geom_core::Sym::<f64>::from_f64(x)
        }),
        survey_edges("arc_edges_point", 0xA2D7, n / 4, 0.0, boxed),
        survey_edges("arc_edges_thin", 0xA2D8, n / 4, 0.1 * zero, boxed),
        survey_edges("arc_edges_wide", 0xA2D9, n / 4, 1e-3, boxed),
    ] {
        assert_eq!(tally.wrong, 0, "{tally:?}");
        let answered = tally.area + tally.empty;
        assert!(5 * answered > tally.refused, "{tally:?}");
        both = (both.0 + tally.area, both.1 + tally.empty);
    }
    assert!(both.0 > 0 && both.1 > 0, "areas, and none: {both:?}");
}

/// What the door says of two faces, named.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Says {
    Area,
    Nothing,
    Refuses,
}

/// Pairs drawn by hand, the second face moved by its offset, and what the
/// door says of each.
fn drawn_by_hand() -> Vec<(&'static str, Drawn, Drawn, [f64; 2], Says)> {
    use Says::{Area, Nothing, Refuses};
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    let arc = |c: [f64; 2], r: f64, span: (f64, f64), forward| {
        Edge::Arc(Arc {
            c,
            tilt: 0.0,
            ra: r,
            rb: r,
            span,
            forward,
        })
    };
    let block = |w: f64, h: f64| {
        vec![
            Edge::Line([-w, -h]),
            Edge::Line([w, -h]),
            Edge::Line([w, h]),
            Edge::Line([-w, h]),
        ]
    };
    let disc = |r: f64| vec![arc([0.0, 0.0], r, (0.0, TAU), true)];
    let one = |l: Loop| Drawn(vec![l]);
    let small = || one(block(0.05, 0.05));
    // The unit block, a corner rounded to 0.5 about (0.5, 0.5): its chord
    // passes 0.35 from there, its arc 0.5.
    let rounded = one(vec![
        Edge::Line([-1.0, -1.0]),
        Edge::Line([1.0, -1.0]),
        arc([0.5, 0.5], 0.5, (0.0, FRAC_PI_2), true),
        Edge::Line([0.5, 1.0]),
        Edge::Line([-1.0, 1.0]),
    ]);
    // A round bite of 0.5 out of its top.
    let bitten = one(vec![
        Edge::Line([-1.0, -1.0]),
        Edge::Line([1.0, -1.0]),
        Edge::Line([1.0, 1.0]),
        arc([0.0, 1.0], 0.5, (PI, TAU), false),
        Edge::Line([-0.5, 1.0]),
        Edge::Line([-1.0, 1.0]),
    ]);
    let holed = Drawn(vec![block(1.0, 1.0), disc(0.5)]);
    let half = one(vec![
        arc([0.0, 0.0], 0.5, (PI, TAU), true),
        Edge::Line([0.5, 0.0]),
    ]);
    // The crescent between two arcs over one chord, above it or below: the
    // two have their corners in common and nothing else.
    let crescent = |up: f64| {
        let t = libm::atan2(0.3, 0.5);
        let turn = if up > 0.0 { 0.0 } else { PI };
        one(vec![
            arc([0.0, 0.0], 0.5, (turn, turn + PI), true),
            arc(
                [0.0, -0.3 * up],
                libm::hypot(0.5, 0.3),
                (turn + t, turn + PI - t),
                false,
            ),
        ])
    };
    vec![
        (
            "past a round, inside its corner",
            rounded.clone(),
            small(),
            [0.92, 0.92],
            Nothing,
        ),
        (
            "between a round and its chord",
            rounded.clone(),
            small(),
            [0.8, 0.8],
            Area,
        ),
        (
            "over a round",
            rounded,
            one(block(0.3, 0.3)),
            [0.9, 0.9],
            Area,
        ),
        ("in a bite", bitten.clone(), small(), [0.0, 0.7], Nothing),
        ("under a bite", bitten.clone(), small(), [0.0, 0.4], Area),
        ("filling a bite", bitten, half, [0.0, 1.0], Refuses),
        (
            "a post on a block",
            one(block(1.0, 1.0)),
            one(disc(0.3)),
            [0.2, 0.1],
            Area,
        ),
        (
            "a post over a side",
            one(block(1.0, 1.0)),
            one(disc(0.3)),
            [1.1, 0.1],
            Area,
        ),
        (
            "a post beside a block",
            one(block(1.0, 1.0)),
            one(disc(0.3)),
            [1.4, 0.1],
            Nothing,
        ),
        (
            "a post against a side",
            one(block(1.0, 1.0)),
            one(disc(0.3)),
            [1.3, 0.1],
            Refuses,
        ),
        (
            "a post against a post",
            one(disc(0.4)),
            one(disc(0.3)),
            [0.7, 0.0],
            Refuses,
        ),
        (
            "two posts, one place",
            one(disc(0.4)),
            one(disc(0.4)),
            [0.0, 0.0],
            Area,
        ),
        (
            "two posts lapped",
            one(disc(0.4)),
            one(disc(0.3)),
            [0.5, 0.2],
            Area,
        ),
        (
            "two crescents, mirrored in one chord",
            crescent(1.0),
            crescent(-1.0),
            [0.0, 0.0],
            Refuses,
        ),
        (
            "over a hole",
            holed.clone(),
            one(block(0.8, 0.8)),
            [0.0, 0.0],
            Area,
        ),
        (
            "partly over a hole",
            holed.clone(),
            one(block(0.3, 0.3)),
            [0.4, 0.4],
            Area,
        ),
        (
            "in a hole",
            holed.clone(),
            one(disc(0.2)),
            [0.1, 0.1],
            Refuses,
        ),
        ("filling a hole", holed, one(disc(0.5)), [0.0, 0.0], Refuses),
    ]
}

/// **Each pair drawn by hand is read as it stands**, either face first, at
/// `T`.
// bounds: chart-region — M9-2 PR-1, the chart-region overlap predicate
fn read_by_hand<T: geom_brep::ScalarLanes + Bounds>() {
    for (name, a, b, by, want) in drawn_by_hand() {
        let back = [T::from_f64(-by[0]), T::from_f64(-by[1])];
        let said = [
            door::<T>(&a, (&b, by.map(T::from_f64)), true, band()),
            door::<T>(&b, (&a, back), true, band()),
        ];
        for (order, said) in ["", ", the other first"].into_iter().zip(said) {
            let says = match said {
                Ok(ChartOverlap::PositiveArea) => Says::Area,
                Ok(ChartOverlap::Empty) => Says::Nothing,
                Err(_) => Says::Refuses,
            };
            assert_eq!(says, want, "{name}{order}: {said:?}");
        }
    }
}

#[test]
fn faces_with_arcs_drawn_by_hand_are_read_as_they_stand() {
    read_by_hand::<f64>();
}

#[test]
fn faces_with_arcs_drawn_by_hand_are_read_as_they_stand_over_an_enclosure() {
    read_by_hand::<Interval>();
}

#[test]
fn faces_with_arcs_drawn_by_hand_are_read_as_they_stand_of_a_symbol() {
    read_by_hand::<geom_core::Sym<f64>>();
}

/// **A disc whose one corner lies on a side of a block it crosses refuses as a
/// touch** where no point is searched for: the crossing there is an end of the
/// arc, so the walk along both boundaries does not know it. Red where a
/// meeting that is no crossing is passed over, which leaves the walk an odd
/// number of crossings and calls the faces corrupt.
#[test]
fn a_disc_that_starts_on_a_side_refuses_as_a_touch() {
    use core::f64::consts::TAU;
    let block = Drawn(vec![vec![
        Edge::Line([-1.0, -1.0]),
        Edge::Line([1.0, -1.0]),
        Edge::Line([1.0, 1.0]),
        Edge::Line([-1.0, 1.0]),
    ]]);
    let (r, from) = (0.5, -0.8);
    let disc = Drawn(vec![vec![Edge::Arc(Arc {
        c: [0.0, 0.0],
        tilt: 0.0,
        ra: r,
        rb: r,
        span: (from, from + TAU),
        forward: true,
    })]]);
    let by = [1.0 - r * libm::cos(from), 0.1];
    let said = door::<f64>(&block, (&disc, by), false, band());
    assert!(
        matches!(said, Err(ChartRegionError::TouchingBoundary)),
        "{said:?}"
    );
}

// ---------------------------------------------------------------- R2 probes

/// What the door may not say of a pair.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Never {
    /// The two share an area: `Empty` is wrong.
    Nothing,
    /// The two share none: `PositiveArea` is wrong.
    Area,
}

fn r2_cases(eps: f64) -> Vec<(String, Drawn, Drawn, [f64; 2], Never)> {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
    let conic = |c: [f64; 2], tilt: f64, ra: f64, rb: f64, span: (f64, f64), forward| Arc {
        c,
        tilt,
        ra,
        rb,
        span,
        forward,
    };
    let arc = |c: [f64; 2], r: f64, span: (f64, f64), forward| {
        Edge::Arc(conic(c, 0.0, r, r, span, forward))
    };
    let block = |w: f64, h: f64| {
        vec![
            Edge::Line([-w, -h]),
            Edge::Line([w, -h]),
            Edge::Line([w, h]),
            Edge::Line([-w, h]),
        ]
    };
    let disc_from = |r: f64, from: f64| vec![arc([0.0, 0.0], r, (from, from + TAU), true)];
    let disc = |r: f64| disc_from(r, 0.0);
    let ellipse = |ra: f64, rb: f64, tilt: f64| {
        vec![Edge::Arc(conic([0.0, 0.0], tilt, ra, rb, (0.0, TAU), true))]
    };
    let one = |l: Loop| Drawn(vec![l]);
    // A slice of the disc of radius r, from the angle a0 to a1.
    let slice = |r: f64, a0: f64, a1: f64| {
        let a = conic([0.0, 0.0], 0.0, r, r, (a0, a1), true);
        one(vec![
            Edge::Line([0.0, 0.0]),
            Edge::Arc(a),
            Edge::Line(a.ends()[1]),
        ])
    };
    // The half disc on the chord from angle a0 to a0 + pi.
    let half = |r: f64, a0: f64| {
        let a = conic([0.0, 0.0], 0.0, r, r, (a0, a0 + PI), true);
        one(vec![Edge::Arc(a), Edge::Line(a.ends()[1])])
    };
    let ring = |out: f64, hole: f64| Drawn(vec![disc(out), disc(hole)]);
    let holed = |hole: f64| Drawn(vec![block(1.0, 1.0), disc(hole)]);
    let mut v: Vec<(String, Drawn, Drawn, [f64; 2], Never)> = Vec::new();
    let mut add = |name: &str, a: Drawn, b: Drawn, by: [f64; 2], never: Never| {
        v.push((name.to_string(), a, b, by, never));
    };
    for (k, d) in [(0.0, "0"), (3.0, "3e"), (30.0, "30e"), (300.0, "300e")] {
        let e = k * eps;
        // Tangent from outside, and apart by a little: no area.
        add(&format!("discs tangent outside +{d}"), one(disc(0.4)), one(disc(0.3)), [0.7 + e, 0.0], Never::Area);
        add(&format!("discs tangent outside, seams elsewhere +{d}"), one(disc_from(0.4, 1.0)), one(disc_from(0.3, 2.5)), [0.7 + e, 0.0], Never::Area);
        add(&format!("discs tangent outside, askew +{d}"), one(disc(0.4)), one(disc(0.3)), [(0.7 + e) * 0.6, (0.7 + e) * 0.8], Never::Area);
        // Tangent from inside: the small one is all inside the large.
        add(&format!("discs tangent inside -{d}"), one(disc(0.4)), one(disc(0.3)), [0.1 - e, 0.0], Never::Nothing);
        add(&format!("discs tangent inside +{d}"), one(disc(0.4)), one(disc(0.3)), [0.1 + e, 0.0], Never::Nothing);
        // Equal circles, shifted a little, seams apart.
        add(&format!("equal discs shifted {d}"), one(disc(0.4)), one(disc_from(0.4, 1.3)), [e, 0.0], Never::Nothing);
        // A disc in a hole: filling it, tangent inside it, clear inside it.
        add(&format!("a disc smaller than its hole by {d}"), holed(0.5), one(disc(0.5 - e)), [0.0, 0.0], Never::Area);
        add(&format!("a disc tangent inside a hole, short by {d}"), holed(0.5), one(disc(0.2)), [0.3 - e, 0.0], Never::Area);
        add(&format!("a disc tangent inside a hole, seams elsewhere, short by {d}"), holed(0.5), one(disc_from(0.2, 2.0)), [0.0, 0.3 - e], Never::Area);
        // An ellipse against a side of a block.
        add(&format!("an ellipse against a side +{d}"), one(block(1.0, 1.0)), one(ellipse(0.5, 0.3, 0.0)), [1.5 + e, 0.2], Never::Area);
        add(&format!("an ellipse on end against a side +{d}"), one(block(1.0, 1.0)), one(ellipse(0.5, 0.3, FRAC_PI_2)), [1.3 + e, 0.2], Never::Area);
        // Two half discs on one chord, one each side.
        add(&format!("half discs back to back +{d}"), half(0.5, 0.0), half(0.5, PI), [0.0, -e], Never::Area);
        add(&format!("half discs back to back, turned, +{d}"), half(0.5, 0.7), half(0.5, 0.7 + PI), [e * libm::sin(0.7), -e * libm::cos(0.7)], Never::Area);
        // Slices of one disc that share a radius alone.
        add(&format!("slices side by side {d}"), slice(0.5, 0.0, FRAC_PI_2 - 2.0 * e), slice(0.5, FRAC_PI_2, PI), [0.0, 0.0], Never::Area);
        // A ring whose hole another ring's disc fills.
        add(&format!("a ring filled by a ring {d}"), ring(1.0, 0.5), ring(0.5 - e, 0.2), [0.0, 0.0], Never::Area);
    }
    for (k, d) in [(30.0, "30e"), (300.0, "300e"), (3e5, "3e5 e")] {
        let e = k * eps;
        add(&format!("discs lapped by {d}"), one(disc(0.4)), one(disc(0.3)), [0.7 - e, 0.0], Never::Nothing);
        add(&format!("a disc larger than its hole by {d}"), holed(0.5), one(disc(0.5 + e)), [0.0, 0.0], Never::Nothing);
        add(&format!("a disc through a hole's wall by {d}"), holed(0.5), one(disc(0.2)), [0.3 + e, 0.0], Never::Nothing);
        add(&format!("an ellipse into a side by {d}"), one(block(1.0, 1.0)), one(ellipse(0.5, 0.3, 0.0)), [1.5 - e, 0.2], Never::Nothing);
        add(&format!("half discs lapped by {d}"), half(0.5, 0.0), half(0.5, PI), [0.0, e], Never::Nothing);
        add(&format!("a ring over a ring by {d}"), ring(1.0, 0.5), ring(0.5 + e, 0.2), [0.0, 0.0], Never::Nothing);
    }
    // Shapes that share a plain area, through arcs of one circle.
    add("the same disc, seams apart", one(disc(0.4)), one(disc_from(0.4, 2.0)), [0.0, 0.0], Never::Nothing);
    add("the same half disc", half(0.5, 0.3), half(0.5, 0.3), [0.0, 0.0], Never::Nothing);
    add("half discs a quarter apart", half(0.5, 0.0), half(0.5, FRAC_PI_2), [0.0, 0.0], Never::Nothing);
    add("a half disc and its disc", half(0.5, 0.0), one(disc(0.5)), [0.0, 0.0], Never::Nothing);
    add("a half disc and its disc, seam on the chord", half(0.5, 0.0), one(disc_from(0.5, PI)), [0.0, 0.0], Never::Nothing);
    add("slices lapped", slice(0.5, 0.0, FRAC_PI_2), slice(0.5, FRAC_PI_4, 3.0 * FRAC_PI_4), [0.0, 0.0], Never::Nothing);
    add("a slice and its disc", slice(0.5, 0.2, 1.9), one(disc(0.5)), [0.0, 0.0], Never::Nothing);
    add("a slice in its ring's hole", slice(0.5, 0.2, 1.9), ring(1.0, 0.5), [0.0, 0.0], Never::Area);
    add("the same ring", ring(1.0, 0.5), ring(1.0, 0.5), [0.0, 0.0], Never::Nothing);
    add("a ring and its disc", ring(1.0, 0.5), one(disc(1.0)), [0.0, 0.0], Never::Nothing);
    add("a ring and a thinner ring", ring(1.0, 0.5), ring(1.0, 0.8), [0.0, 0.0], Never::Nothing);
    add("ring and the ring in its hole", ring(1.0, 0.5), ring(0.5, 0.2), [0.0, 0.0], Never::Area);
    add("a disc through the centre of a disc", one(disc(0.4)), one(disc(0.4)), [0.4, 0.0], Never::Nothing);
    add("ellipses crossed", one(ellipse(0.5, 0.2, 0.0)), one(ellipse(0.5, 0.2, FRAC_PI_2)), [0.0, 0.0], Never::Nothing);
    add("the same ellipse", one(ellipse(0.5, 0.2, 0.4)), one(ellipse(0.5, 0.2, 0.4)), [0.0, 0.0], Never::Nothing);
    add("an ellipse and the disc inside it", one(ellipse(0.5, 0.3, 0.0)), one(disc(0.3)), [0.0, 0.0], Never::Nothing);
    add("an ellipse and the disc about it", one(ellipse(0.5, 0.3, 0.0)), one(disc(0.5)), [0.0, 0.0], Never::Nothing);
    add("ellipses end to end", one(ellipse(0.5, 0.2, 0.0)), one(ellipse(0.5, 0.2, 0.0)), [1.0, 0.0], Never::Area);
    add("ellipses side to side", one(ellipse(0.5, 0.2, 0.0)), one(ellipse(0.5, 0.2, 0.0)), [0.0, 0.4], Never::Area);
    add("a disc in a block's corner, tangent to two sides", one(block(1.0, 1.0)), one(disc(0.3)), [0.7, 0.7], Never::Nothing);
    add("a disc outside a block's corner, on the corner", one(block(1.0, 1.0)), one(disc(0.3)), [1.0 + 0.3 * core::f64::consts::FRAC_1_SQRT_2, 1.0 + 0.3 * core::f64::consts::FRAC_1_SQRT_2], Never::Area);
    add("a disc whose seam is the block's corner, outside", one(block(1.0, 1.0)), one(disc_from(0.3, PI + FRAC_PI_4)), [1.0 + 0.3 * core::f64::consts::FRAC_1_SQRT_2, 1.0 + 0.3 * core::f64::consts::FRAC_1_SQRT_2], Never::Area);
    add("a block inscribed in a disc", one(disc(core::f64::consts::SQRT_2)), one(block(1.0, 1.0)), [0.0, 0.0], Never::Nothing);
    add("a block in a hole it is inscribed in", Drawn(vec![block(2.0, 2.0), disc(core::f64::consts::SQRT_2)]), one(block(1.0, 1.0)), [0.0, 0.0], Never::Area);
    v
}

fn r2_read<T: geom_brep::ScalarLanes + Bounds>(lane: &str) -> usize {
    let eps = Tol::witness().eps();
    let mut wrong = 0;
    for (name, a, b, by, never) in r2_cases(eps) {
        for (pose, shift, turn) in [("as drawn", [0.0, 0.0], 0.0), ("turned", [0.3, -0.2], 0.83)] {
            // Turn the pair as one: the second face's offset turns with it.
            let (s, c) = libm::sincos(turn);
            let by = [by[0] * c - by[1] * s, by[0] * s + by[1] * c];
            let (a, b) = (a.moved(shift, turn), b.moved(shift, turn));
            let back = [T::from_f64(-by[0]), T::from_f64(-by[1])];
            for witness in [true, false] {
                let said = [
                    door::<T>(&a, (&b, by.map(T::from_f64)), witness, band()),
                    door::<T>(&b, (&a, back), witness, band()),
                ];
                for (order, said) in ["", ", the other first"].into_iter().zip(said) {
                    let bad = match (&said, never) {
                        (Ok(ChartOverlap::PositiveArea), Never::Area)
                        | (Ok(ChartOverlap::Empty), Never::Nothing) => true,
                        _ => false,
                    };
                    let short = match &said {
                        Ok(x) => format!("{x:?}"),
                        Err(e) => format!("refused: {e:?}").chars().take(60).collect(),
                    };
                    println!(
                        "{} [{lane}] {name}{order} ({pose}, witness {witness}): {short}",
                        if bad { "WRONG" } else { "ok" }
                    );
                    wrong += usize::from(bad);
                }
            }
        }
    }
    wrong
}

#[test]
fn r2_pairs_drawn_by_hand_are_never_read_wrong() {
    assert_eq!(r2_read::<f64>("f64"), 0);
}

#[test]
fn r2_pairs_drawn_by_hand_are_never_read_wrong_over_an_enclosure() {
    assert_eq!(r2_read::<Interval>("interval"), 0);
}

#[test]
fn r2_pairs_drawn_by_hand_are_never_read_wrong_of_a_symbol() {
    assert_eq!(r2_read::<geom_core::Sym<f64>>("sym"), 0);
}
