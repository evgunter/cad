//! **A ring's side over a box is every member's** (`pcurves_rings`,
//! `chain_parity`): random outlines whose coefficients, spans and query
//! have width, read at a box scalar and held against point members of the
//! box by an oracle of their own, a dense polyline's winding; and the
//! readings a box alone meets. Outlines are drawn on half-integers, so
//! that levels coincide. An undecided reading is never wrong here; a side
//! some member parts from always is.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Surface;
use geom_brep::{Channel, Pcurve, Period};
use geom_core::predicate::Band;
use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{Decide, InfSpeed, Interval, Point2, Point3, Real, Sym, Tol, Vec3};

use test_utils::fuzz::{Rng, replay, scaled, start};

use super::{Outer, PIECE_VISITS, Piece, RingMiss, Side};
use crate::chain_parity::ray_parity_as;

fn pick(r: &mut Rng, of: &[f64]) -> f64 {
    of[r.below(of.len())]
}

/// `k/2` for a random `k < n`.
#[allow(clippy::cast_precision_loss)] // a handful
fn half(r: &mut Rng, n: usize) -> f64 {
    0.5 * r.below(n) as f64
}

/// A bracket about a half-integer up to `reach`, so that levels coincide.
fn bracket_near(r: &mut Rng, reach: usize, widths: &[f64]) -> (f64, f64) {
    let c = half(r, 2 * reach + 1);
    let w = pick(r, widths);
    match r.below(3) {
        0 => (c - w / 2.0, c + w / 2.0),
        1 => (c, c + w),
        _ => (c - w, c),
    }
}

/// A member of a bracket, an end of it half the time.
fn member_of(r: &mut Rng, (lo, hi): (f64, f64)) -> f64 {
    match r.below(4) {
        0 => lo,
        1 => hi,
        _ => (lo + r.unit() * (hi - lo)).clamp(lo, hi),
    }
}

const WIDTHS: [f64; 8] = [0.0, 0.0, 1e-15, 1e-12, 1e-3, 0.1, 0.4, 1.0];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn plane<T: Real>() -> Surface<T> {
    let x = T::from_f64;
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(x(0.0), x(0.0), x(0.0)),
            Vec3::new(x(0.0), x(0.0), x(1.0)),
            Vec3::new(x(1.0), x(0.0), x(0.0)),
        ),
    }
}

/// The parity of `q` in the closed polyline `p`, and its distance from it.
fn polyline(p: &[[f64; 2]], q: [f64; 2]) -> (bool, f64) {
    let (mut turn, mut near) = (0.0f64, f64::INFINITY);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (ax, ay, bx, by) = (a[0] - q[0], a[1] - q[1], b[0] - q[0], b[1] - q[1]);
        turn += (ax * by - ay * bx).atan2(ax * bx + ay * by);
        let (dx, dy) = (bx - ax, by - ay);
        let l = dx * dx + dy * dy;
        let t = if l > 0.0 {
            (-(ax * dx + ay * dy) / l).clamp(0.0, 1.0)
        } else {
            0.0
        };
        near = near.min((ax + t * dx).hypot(ay + t * dy));
    }
    #[allow(clippy::cast_possible_truncation)]
    let wound = (turn / core::f64::consts::TAU).round() as i64;
    (wound % 2 != 0, near)
}

/// One row's brackets: each channel's `c, a, b, l`, the span, the sense.
struct Row {
    ch: [[(f64, f64); 4]; 2],
    span: [(f64, f64); 2],
    plus: bool,
}

fn row_at<T: Decide<Value = T>>(
    row: &Row,
    mut x: impl FnMut((f64, f64)) -> T,
) -> (Pcurve<T>, (T, T), bool) {
    let [u, v] = row.ch.map(|[c, a, b, l]| Channel::Free {
        c: x(c),
        a: x(a),
        b: x(b),
        l: x(l),
    });
    let span = (x(row.span[0]), x(row.span[1]));
    (Pcurve::Harmonic { u, v }, span, row.plus)
}

fn lift_of<T: Decide<Value = T>>(rows: &[(Pcurve<T>, (T, T), bool)]) -> crate::pcurves::Lift<T> {
    crate::pcurves::Lift::stated_for_tests(
        rows.iter()
            .map(|(p, s, plus)| crate::pcurves::LiftedRow::stated_for_tests(p.clone(), *s, *plus))
            .collect(),
        Some(crate::joint::Winding::of([])),
    )
}

/// **No member of a random outline over a box parts from the side read**:
/// straight and round rows, walked both ways, joined by segments, spans
/// and coefficients wide, levels coinciding.
#[test]
fn no_member_of_a_random_outline_parts_from_its_side() {
    let mut r = start("ring_side_outlines");
    for case in 0..scaled(60) {
        let n = 2 + r.below(5);
        let widths: &[f64] = if case % 3 == 0 { &WIDTHS[..4] } else { &WIDTHS };
        let zero = (0.0, 0.0);
        let mut last: Option<[(f64, f64); 2]> = None;
        let rows: Vec<Row> = (0..n)
            .map(|_| {
                let from = match last {
                    Some(p) if r.below(2) == 0 => p,
                    _ => [
                        bracket_near(&mut r, 6, widths),
                        bracket_near(&mut r, 6, widths),
                    ],
                };
                if r.below(2) == 0 {
                    // A line; horizontal, vertical or of no length at times.
                    let mut l = [
                        bracket_near(&mut r, 4, widths),
                        bracket_near(&mut r, 4, widths),
                    ];
                    for x in &mut l {
                        if r.below(2) == 0 {
                            *x = (-x.1, -x.0);
                        }
                        if r.below(3) == 0 {
                            *x = zero;
                        }
                    }
                    last = Some([0, 1].map(|k| (from[k].0 + l[k].0, from[k].1 + l[k].1)));
                    let e = pick(&mut r, &[0.0, 1e-12, 0.1]);
                    Row {
                        ch: [0, 1].map(|k| [from[k], zero, zero, l[k]]),
                        span: [(0.0, e), (1.0 - e, 1.0)],
                        plus: r.below(2) == 0,
                    }
                } else {
                    last = None;
                    let rad = bracket_near(&mut r, 3, widths);
                    let e = pick(&mut r, &[0.0, 1e-12, 0.1]);
                    let t0 = half(&mut r, 8) * core::f64::consts::FRAC_PI_2;
                    let t1 = t0 + (1 + r.below(8)) as f64 * core::f64::consts::FRAC_PI_4;
                    Row {
                        ch: [[from[0], rad, zero, zero], [from[1], zero, rad, zero]],
                        span: [(t0, t0 + e), (t1 - e, t1)],
                        plus: r.below(2) == 0,
                    }
                }
            })
            .collect();
        let qw = pick(&mut r, &[0.0, 0.0, 1e-12, 0.1]);
        let q = [0, 1].map(|_| {
            let c = half(&mut r, 17) - 1.0;
            (c, c + qw)
        });
        let i = |(lo, hi): (f64, f64)| Interval::from_bounds(lo, hi);
        let boxed: Vec<_> = rows.iter().map(|row| row_at(row, i)).collect();
        let (lift, chart) = (lift_of(&boxed), plane::<Interval>());
        let outer = Outer::of(&lift, &chart, None);
        let inside = match outer.side(Point2::new(i(q[0]), i(q[1])), band()) {
            Side::Near(_) => continue,
            Side::In => true,
            Side::Out => false,
        };
        for _ in 0..12 {
            let member: Vec<_> = rows
                .iter()
                .map(|row| row_at(row, |x| member_of(&mut r, x)))
                .collect();
            let at = [member_of(&mut r, q[0]), member_of(&mut r, q[1])];
            let mut p = Vec::new();
            for (image, (t0, t1), plus) in &member {
                for k in 0..=200 {
                    let k = if *plus { k } else { 200 - k };
                    let e = image.eval(t0 + (t1 - t0) * f64::from(k) / 200.0);
                    p.push([e.x, e.y]);
                }
            }
            let (want, way) = polyline(&p, at);
            assert!(
                way < 2e-3 || want == inside,
                "case {case}: read {inside}, member at {at:?} is {want}, {way} off; {}",
                replay()
            );
        }
    }
}

/// **The same of a spline chain**: rational arcs whose nodes and weights
/// have width.
#[test]
fn no_member_of_a_random_spline_chain_parts_from_its_side() {
    use crate::spline_trim::Piece as Bezier;
    let mut r = start("ring_side_spline_chains");
    for case in 0..scaled(60) {
        let n = 2 + r.below(4);
        let widths: &[f64] = if case % 3 == 0 {
            &WIDTHS[..4]
        } else {
            &WIDTHS[..7]
        };
        let node = |r: &mut Rng| {
            let w = pick(r, &[0.5, 1.0, 2.0]);
            let e = pick(r, &[0.0, 1e-12, 0.05]);
            let [u, v] = [0, 1].map(|_| bracket_near(r, 6, widths));
            [(u.0 * w, u.1 * w), (v.0 * w, v.1 * w), (w - e, w + e)]
        };
        let corners: Vec<_> = (0..n).map(|_| node(&mut r)).collect();
        let nets: Vec<Vec<[(f64, f64); 3]>> = (0..n)
            .map(|k| {
                let mut net = vec![corners[k]];
                for _ in 0..r.below(3) {
                    net.push(node(&mut r));
                }
                net.push(corners[(k + 1) % n]);
                net
            })
            .collect();
        let qw = pick(&mut r, &[0.0, 1e-12, 0.1, 0.5]);
        let c = [0, 1].map(|_| half(&mut r, 15) - 0.5);
        let rect = crate::spline_trim::Rect {
            u: (c[0], c[0] + qw),
            v: (c[1], c[1] + qw),
        };
        let chain: Vec<Bezier<Interval>> = nets
            .iter()
            .map(|net| Bezier {
                net: net
                    .iter()
                    .map(|h| h.map(|(lo, hi)| Interval::from_bounds(lo, hi)))
                    .collect(),
            })
            .collect();
        let arm = InfSpeed::new(Interval::one());
        let inside = match ray_parity_as(
            geom_core::test_support::StandIn::Reading,
            &chain,
            rect,
            (arm, arm),
            PIECE_VISITS,
            band(),
        ) {
            Side::Near(_) => continue,
            Side::In => true,
            Side::Out => false,
        };
        for _ in 0..8 {
            let at: Vec<[f64; 3]> = corners
                .iter()
                .map(|h| h.map(|x| member_of(&mut r, x)))
                .collect();
            let q = [member_of(&mut r, rect.u), member_of(&mut r, rect.v)];
            let mut p = Vec::new();
            for (k, net) in nets.iter().enumerate() {
                let mut m: Vec<[f64; 3]> = net
                    .iter()
                    .map(|h| h.map(|x| member_of(&mut r, x)))
                    .collect();
                m[0] = at[k];
                *m.last_mut().unwrap() = at[(k + 1) % n];
                for s in 0..200 {
                    let t = f64::from(s) / 200.0;
                    let mut row = m.clone();
                    while row.len() > 1 {
                        row = row
                            .windows(2)
                            .map(|w| [0, 1, 2].map(|c| w[0][c] + (w[1][c] - w[0][c]) * t))
                            .collect();
                    }
                    p.push([row[0][0] / row[0][2], row[0][1] / row[0][2]]);
                }
            }
            let (want, way) = polyline(&p, q);
            assert!(
                way < 2e-3 || want == inside,
                "case {case}: read {inside}, member at {q:?} is {want}, {way} off; {}",
                replay()
            );
        }
    }
}

/// A unit torus-like chart, closed in both channels.
fn torus<T: Decide<Value = T>>() -> Surface<T> {
    let x = T::from_f64;
    Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(x(0.0), x(0.0), x(0.0)),
            Vec3::new(x(0.0), x(0.0), x(1.0)),
            Vec3::new(x(1.0), x(0.0), x(0.0)),
        ),
        ring: geom::RingTorus::fixture(x(3.0), x(1.0), Tol::witness()),
    }
}

/// The deck that puts the ring's point `at` in the chain of segments
/// through `c`, or why none does.
fn deck<T: Decide<Value = T>>(
    c: &[Point2<T>],
    at: Point2<T>,
    turn: T,
) -> Result<(i32, i32), &'static str> {
    let surface = torus::<T>();
    let n = c.len();
    let pieces = (0..n)
        .map(|i| Piece::Segment(c[i], c[(i + 1) % n]))
        .collect();
    let period = Period::new(turn);
    Outer::<T>::from_pieces(pieces, &surface, Some(period))
        .place(at, [Some(period), Some(period)], band())
        .map(|shift| (shift.deck.u, shift.deck.v))
        .map_err(|m| match m {
            RingMiss::NoShift => "none",
            RingMiss::Shifts => "two",
            RingMiss::Copies => "copies",
            RingMiss::Undecided(_) => "undecided",
        })
}

/// **The deck read over a box is every member's**: rectangles and slanted
/// quadrilaterals on a unit torus-like chart closed in both channels,
/// astride the seam, their corners and the ring's point wide.
#[test]
fn no_member_parts_from_the_deck_its_box_reads() {
    use core::f64::consts::TAU;
    let mut r = start("ring_side_decks");
    for case in 0..scaled(60) {
        let (w, h) = (1.0 + 4.0 * r.unit(), 1.0 + 4.0 * r.unit());
        let base = [
            pick(&mut r, &[-w / 2.0, 0.0, TAU - w / 2.0]),
            pick(&mut r, &[-h / 2.0, 0.0, TAU - h]),
        ];
        let widths = [0.0, 1e-15, 1e-3, 0.1];
        let c: Vec<[(f64, f64); 2]> = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
            .iter()
            .map(|&(u, v)| {
                [base[0] + u, base[1] + v].map(|x| {
                    let e = pick(&mut r, &widths);
                    (x - e, x + e)
                })
            })
            .collect();
        let far = [0, 1].map(|_| TAU * (r.below(5) as f64 - 2.0));
        let at = [0, 1].map(|k| {
            let x = base[k] + pick(&mut r, &[0.0, 0.2, 0.5, 0.8, 1.2]) * [w, h][k] + far[k];
            let e = pick(&mut r, &widths);
            (x - e, x + e)
        });
        let i = |(lo, hi)| Interval::from_bounds(lo, hi);
        let corners: Vec<_> = c.iter().map(|p| Point2::new(i(p[0]), i(p[1]))).collect();
        let read = deck(&corners, Point2::new(i(at[0]), i(at[1])), Interval::tau());
        match read {
            Ok(_) | Err("none") => {}
            Err("undecided") => continue,
            Err(other) => panic!("case {case}: {other}"),
        }
        for _ in 0..6 {
            let m: Vec<_> = c
                .iter()
                .map(|p| Point2::new(member_of(&mut r, p[0]), member_of(&mut r, p[1])))
                .collect();
            let q = Point2::new(member_of(&mut r, at[0]), member_of(&mut r, at[1]));
            assert_eq!(deck(&m, q, TAU), read, "case {case}; {}", replay());
        }
    }
}

/// **At `Sym<Interval>` a clearance may be decided where the brackets
/// overlap**, the ends and the query moving with one parameter: the side
/// read is every member's still.
#[test]
fn no_member_parts_from_a_side_read_through_its_expression() {
    fn at<T: Real>(k: [f64; 3], h: T) -> T {
        T::from_f64(k[0]) + T::from_f64(k[1]) * h + T::from_f64(k[2]) * h * h
    }
    fn read<T: Decide<Value = T>>(c: &[[[f64; 3]; 2]], q: [[f64; 3]; 2], h: T) -> Option<bool> {
        let chart = plane::<T>();
        let n = c.len();
        let p: Vec<_> = c
            .iter()
            .map(|k| Point2::new(at(k[0], h), at(k[1], h)))
            .collect();
        let pieces: Vec<_> = (0..n)
            .map(|i| Piece::Segment(p[i], p[(i + 1) % n]))
            .collect();
        let q = Point2::new(at(q[0], h), at(q[1], h));
        match Outer::<T>::from_pieces(pieces, &chart, None).side(q, band()) {
            Side::In => Some(true),
            Side::Out => Some(false),
            Side::Near(_) => None,
        }
    }
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let mut r = start("ring_side_expressions");
    for case in 0..scaled(12) {
        let k = |r: &mut Rng, m: &[f64]| [half(r, 13), pick(r, m), pick(r, m)];
        let moves = [0.0, 0.0, 1.0, -1.0, 2.0];
        let common = [
            [0.0, pick(&mut r, &moves), pick(&mut r, &moves)],
            [0.0, pick(&mut r, &moves), pick(&mut r, &moves)],
        ];
        let point = |r: &mut Rng| {
            [0, 1].map(|c| {
                let own = k(
                    r,
                    if case % 2 == 0 {
                        &[0.0]
                    } else {
                        &[0.0, 0.0, 0.0, 0.5]
                    },
                );
                [0, 1, 2].map(|j| own[j] + common[c][j])
            })
        };
        let n = 3 + r.below(4);
        let c: Vec<_> = (0..n).map(|_| point(&mut r)).collect();
        let q = point(&mut r);
        let (lo, hi) = (
            pick(&mut r, &[-1.0, 0.0, 0.5]),
            pick(&mut r, &[0.6, 1.0, 2.0]),
        );
        let side = with_session(budget, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("h"));
            let h = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            read(&c, q, h)
        })
        .0;
        let Some(inside) = side else { continue };
        for j in 0..=20 {
            let h = lo + (hi - lo) * f64::from(j) / 20.0;
            if let Some(m) = read(&c, q, h) {
                assert_eq!(
                    m,
                    inside,
                    "case {case}: h = {h} of [{lo}, {hi}], {c:?} at {q:?}; {}",
                    replay()
                );
            }
        }
    }
}

/// **A box with no end in a channel does not stand off a query there**,
/// though its two ends have places: the square `[0, 10]²` asked at
/// `(5, 2)`, its bottom edge's box without a `u` bracket and placed, at
/// one corner, over the ray. Red where the ends' places fill the missing
/// bracket in, which reads the edge as lying between them.
#[test]
fn a_box_with_no_bracket_is_not_filled_in_by_its_ends_places() {
    use crate::chain_parity::{ChainPiece, Gap, PieceBox, RayQuery, gap};
    #[derive(Clone)]
    struct Blind {
        ends: [[f64; 2]; 2],
        extent: [Option<(f64, f64)>; 2],
    }
    impl ChainPiece<f64> for Blind {
        type Query = [f64; 2];
        fn ray(q: [f64; 2]) -> RayQuery {
            RayQuery {
                centre: q,
                rect: q.map(|x| (x, x)),
            }
        }
        fn boxed(&self, q: [f64; 2]) -> Option<PieceBox<f64>> {
            Some(PieceBox {
                gap: [0, 1].map(|k| {
                    let way = self.extent[k].map_or(f64::NAN, |x| gap((q[k], q[k]), x));
                    Gap::Bound(way)
                }),
                extent: self.extent,
            })
        }
        fn ends(&self) -> ([f64; 2], [f64; 2]) {
            (self.ends[0], self.ends[1])
        }
        fn halves(&self) -> (Self, Self) {
            (self.clone(), self.clone())
        }
        fn tips(&self) -> [Self; 2] {
            [self.clone(), self.clone()]
        }
    }
    // The bottom edge runs out past the query to `u = 20` and back, in
    // `v <= 1`; its ends are placed at `(0, 0)` and `(0, 3)`.
    let chain = [Blind {
        ends: [[0.0, 0.0], [0.0, 3.0]],
        extent: [None, Some((0.0, 1.0))],
    }];
    let arm = InfSpeed::new(1.0);
    let side = ray_parity_as(
        geom_core::test_support::StandIn::Reading,
        &chain,
        [5.0, 2.0],
        (arm, arm),
        1 << 10,
        band(),
    );
    assert!(matches!(side, Side::Near(_)), "{side:?}");
}

/// **A side over a box is read by outer ends, not by middles**: a query at
/// `u = 0.1 + (h − h·h) − h(1 − h)` is at `0.1` at every member, and its
/// own bracket over `h ∈ [0, 1]` is `[−1.9, 1.1]`. Its clearance from the
/// wall `u = 0` is decided at `Sym` through the expression, past a
/// bracket that holds the wall, and at the bracket's middle it lies
/// across it.
#[test]
fn a_side_decided_through_its_expression_is_not_read_at_middles() {
    fn read<T: Decide<Value = T>>(h: T) -> Side {
        let x = T::from_f64;
        let chart = plane::<T>();
        let c =
            [(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (0.0, 1.0)].map(|(u, v)| Point2::new(x(u), x(v)));
        let pieces = (0..4)
            .map(|i| Piece::Segment(c[i], c[(i + 1) % 4]))
            .collect();
        let u = x(0.1) + (h - h * h) - h * (T::one() - h);
        Outer::<T>::from_pieces(pieces, &chart, None).side(Point2::new(u, x(0.5)), band())
    }
    for h in [0.0, 0.25, 0.5, 1.0] {
        assert!(matches!(read(h), Side::In), "h = {h}");
    }
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let side = with_session(budget, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("h"));
        read(Sym::param_over(
            symbol,
            Interval::from_bounds(0.0, 1.0),
            0.0,
            1.0,
        ))
    })
    .0;
    assert!(
        !matches!(side, Side::Out),
        "inside at every member: {side:?}"
    );
}

/// **A ring undecided only because its box is wide is a cue to bisect**,
/// not a sliver: beside a sphere's pole and beside a cone's apex, a point
/// whose lever's floor is zero over the box places over half of it.
#[test]
fn a_ring_undecided_by_its_boxs_width_is_no_sliver() {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    let i = Interval::from_bounds;
    let frame = geom::Frame::new(
        Point3::new(i(0.0, 0.0), i(0.0, 0.0), i(0.0, 0.0)),
        Vec3::new(i(0.0, 0.0), i(0.0, 0.0), i(1.0, 1.0)),
        Vec3::new(i(1.0, 1.0), i(0.0, 0.0), i(0.0, 0.0)),
    );
    let sphere = Surface::Sphere {
        frame,
        radius: geom::Radius::fixture(i(1.0, 1.0), Tol::witness()),
    };
    let cone = Surface::Cone(geom::Cone::at_apex(
        frame,
        geom::ConeSlope::fixture_half_angle(i(0.4, 0.4)),
    ));
    let turn = Period::new(Interval::tau());
    for (what, chart, v_turn, (v0, v1), good, wide) in [
        (
            "sphere",
            &sphere,
            Some(turn),
            (-1.2, FRAC_PI_2),
            i(0.5, 1.0),
            i(0.5, 1.57),
        ),
        ("cone", &cone, None, (0.0, 1.0), i(0.4, 0.6), i(0.001, 0.6)),
    ] {
        let c =
            [(PI, v0), (TAU, v0), (TAU, v1), (PI, v1)].map(|(u, v)| Point2::new(i(u, u), i(v, v)));
        let pieces = (0..4)
            .map(|k| Piece::Segment(c[k], c[(k + 1) % 4]))
            .collect();
        let outer = Outer::<Interval>::from_pieces(pieces, chart, v_turn);
        let place = |v: Interval| {
            let bracket = geom_core::k_stats::Bracket::open();
            let read = outer.place(Point2::new(i(4.5, 4.5), v), [Some(turn), v_turn], band());
            let read = super::placed::<Interval>(read, crate::entity::LoopKey::default(), band());
            (read, bracket.finish().escalations)
        };
        let (read, _) = place(good);
        assert!(read.is_ok(), "{what}: {read:?}");
        let (read, log) = place(wide);
        assert!(read.is_err(), "{what}");
        let first = log.first().unwrap().source;
        assert!(
            crate::clearance::sliver(&first).is_none(),
            "{what}: a sliver, which E6 never bisects: {first:?}"
        );
    }
}

/// **Each kind of shape the random rows draw is read on both sides over
/// real width**, so those rows compare sides and do not only pass over
/// undecided ones: an outline of straight rows and a round one, a chain
/// of rational arcs, and a quadrilateral astride no seam asked from two
/// periods off, every corner a tenth wide.
#[test]
fn every_shape_drawn_is_decided_on_both_sides_over_real_width() {
    use core::f64::consts::{FRAC_PI_2, TAU};
    let i = |(lo, hi): (f64, f64)| Interval::from_bounds(lo, hi);
    let wide = |x: f64| (x - 0.05, x + 0.05);
    // Both shapes hold `[0, 4]²` and bulge past its right side.
    let asked = [(2.0, 2.0, true), (8.0, 2.0, false), (-2.0, 2.0, false)];

    let zero = (0.0, 0.0);
    let line = |from: [f64; 2], l: [f64; 2]| Row {
        ch: [0, 1].map(|k| [wide(from[k]), zero, zero, (l[k], l[k])]),
        span: [(0.0, 0.0), (1.0, 1.0)],
        plus: true,
    };
    let rows = [
        line([0.0, 0.0], [4.0, 0.0]),
        Row {
            ch: [
                [wide(4.0), (2.0, 2.0), zero, zero],
                [wide(2.0), zero, (2.0, 2.0), zero],
            ],
            span: [
                (3.0 * FRAC_PI_2, 3.0 * FRAC_PI_2),
                (5.0 * FRAC_PI_2, 5.0 * FRAC_PI_2),
            ],
            plus: true,
        },
        line([4.0, 4.0], [-4.0, 0.0]),
        line([0.0, 4.0], [0.0, -4.0]),
    ];
    let boxed: Vec<_> = rows.iter().map(|row| row_at(row, i)).collect();
    let (lift, chart) = (lift_of(&boxed), plane::<Interval>());
    let outer = Outer::of(&lift, &chart, None);

    let node = |u: f64, v: f64| [i(wide(u)), i(wide(v)), i((0.99, 1.01))];
    let chain: Vec<crate::spline_trim::Piece<Interval>> = [
        vec![node(0.0, 0.0), node(4.0, 0.0)],
        vec![node(4.0, 0.0), node(6.0, 2.0), node(4.0, 4.0)],
        vec![node(4.0, 4.0), node(0.0, 4.0)],
        vec![node(0.0, 4.0), node(0.0, 0.0)],
    ]
    .into_iter()
    .map(|net| crate::spline_trim::Piece { net })
    .collect();

    for (u, v, inside) in asked {
        let want = |side: &Side| match side {
            Side::In => inside,
            Side::Out => !inside,
            Side::Near(_) => false,
        };
        let side = outer.side(Point2::new(i(wide(u)), i(wide(v))), band());
        assert!(want(&side), "the outline at ({u}, {v}): {side:?}");
        let rect = crate::spline_trim::Rect {
            u: wide(u),
            v: wide(v),
        };
        let arm = InfSpeed::new(Interval::one());
        let side = ray_parity_as(
            geom_core::test_support::StandIn::Reading,
            &chain,
            rect,
            (arm, arm),
            PIECE_VISITS,
            band(),
        );
        assert!(want(&side), "the chain at ({u}, {v}): {side:?}");
    }

    let at = |u: f64, v: f64| Point2::new(i(wide(u)), i(wide(v)));
    let corners = [at(0.0, 0.0), at(3.0, 0.0), at(3.0, 3.0), at(0.0, 3.0)];
    let read = |u: f64, v: f64| deck(&corners, at(u, v), Interval::tau());
    assert_eq!(read(1.5 + 2.0 * TAU, 1.5 - TAU), Ok((-2, 1)));
    assert_eq!(read(4.5, 1.5), Err("none"));
}

/// **A wall over a box is read by its box's outer ends**: the wall
/// `u = h(1 − h) − (h − h·h)` stands at `0` at every member, and its own
/// bracket over `h ∈ [0, 1]` is `[−1, 2]`. Its clearance from a query at
/// `0.1` is decided at `Sym` through the expression, past a bracket that
/// holds the query; at its middle, or at its lower end's upper bound, the
/// wall lies across it. Red where a piece's box is read by its inner ends.
#[test]
fn a_wall_decided_through_its_expression_is_read_by_its_outer_ends() {
    fn read<T: Decide<Value = T>>(h: T) -> Side {
        let x = T::from_f64;
        let chart = plane::<T>();
        let still = |c: T| Channel::Free {
            c,
            a: x(0.0),
            b: x(0.0),
            l: x(0.0),
        };
        let along = |c: f64, l: f64| Channel::Free {
            c: x(c),
            a: x(0.0),
            b: x(0.0),
            l: x(l),
        };
        let wall = h * (T::one() - h) - (h - h * h);
        let unit = (x(0.0), x(1.0));
        let lift = lift_of(&[
            (
                Pcurve::Harmonic {
                    u: along(0.0, 4.0),
                    v: still(x(0.0)),
                },
                unit,
                true,
            ),
            (
                Pcurve::Harmonic {
                    u: still(x(4.0)),
                    v: along(0.0, 1.0),
                },
                unit,
                true,
            ),
            (
                Pcurve::Harmonic {
                    u: along(4.0, -4.0),
                    v: still(x(1.0)),
                },
                unit,
                true,
            ),
            (
                Pcurve::Harmonic {
                    u: still(wall),
                    v: along(1.0, -1.0),
                },
                unit,
                true,
            ),
        ]);
        Outer::<T>::of(&lift, &chart, None).side(at_point(x(0.1), x(0.5)), band())
    }
    fn at_point<T: Real>(u: T, v: T) -> Point2<T> {
        Point2::new(u, v)
    }
    for h in [0.0, 0.25, 0.5, 1.0] {
        assert!(matches!(read(h), Side::In), "h = {h}");
    }
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let side = with_session(budget, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("h"));
        read(Sym::param_over(
            symbol,
            Interval::from_bounds(0.0, 1.0),
            0.0,
            1.0,
        ))
    })
    .0;
    assert!(
        !matches!(side, Side::Out),
        "inside at every member: {side:?}"
    );
}

/// **A piece whose halves are each as wide as the whole is not at its
/// floor.** One closed edge round a thin lens on the diagonal of
/// `[0, 1]²`, cut at one tip: each half runs from tip to tip, so its box is
/// the whole's, and the query `(0.9, 0.1)`, `0.5` off the lens, is clear of
/// it after a few halvings more. Red where a first halving that takes
/// nothing off the box is read as no halving taking anything off
/// (`chain_parity::never_clear`).
#[test]
fn a_lens_on_the_diagonal_is_not_at_its_floor() {
    use crate::chain_parity::{ChainSideStop, ChainSideUnread};
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0], 1);
    let corners = [(0.0, 0.0), (0.6, 0.4), (1.0, 1.0), (0.4, 0.6), (0.0, 0.0)];
    let image = geom_brep::LiftedImage::Placed(Pcurve::General(std::sync::Arc::new(
        geom::NurbsCurve2::new(
            knots.unwrap(),
            corners.iter().map(|&(u, v)| Point2::new(u, v)).collect(),
            vec![1.0; 5],
        )
        .unwrap(),
    )));
    let chain = [Piece::image(&image, (0.0, 4.0))];
    let read = |visits| {
        let arm = InfSpeed::new(1.0);
        ray_parity_as(
            geom_core::test_support::StandIn::Reading,
            &chain,
            Point2::new(0.9, 0.1),
            (arm, arm),
            visits,
            band(),
        )
    };
    let whole = read(PIECE_VISITS);
    assert!(matches!(whole, Side::Out), "more work answers: {whole:?}");
    let short = read(0);
    assert!(
        matches!(
            short,
            Side::Near(ChainSideUnread::Stopped(ChainSideStop::Work(_)))
        ),
        "so a bound that ran out is no floor: {short:?}"
    );
}
