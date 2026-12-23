//! NEVER MERGE: review rows on a ring's side over a box (`pcurves_rings`,
//! `chain_parity`): random outlines whose coefficients, spans and query
//! have width, read at a box scalar and held against point members of the
//! box by an oracle of their own, a dense polyline's winding.

use geom::Surface;
use geom_brep::{Channel, Pcurve, Period};
use geom_core::predicate::Band;
use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{Decide, InfSpeed, Interval, Point2, Point3, Real, Sym, Tol, Vec3};

use super::{Outer, PIECE_VISITS, Piece, RingMiss, Side};
use crate::chain_parity::ray_parity_as;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        usize::try_from((self.next() >> 11) % n as u64).unwrap()
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick(&mut self, of: &[f64]) -> f64 {
        of[self.below(of.len())]
    }
    /// A bracket about a half-integer, so that levels coincide.
    fn wide(&mut self, reach: usize, widths: &[f64]) -> (f64, f64) {
        let c = 0.5 * self.below(2 * reach + 1) as f64;
        let w = self.pick(widths);
        match self.below(3) {
            0 => (c - w / 2.0, c + w / 2.0),
            1 => (c, c + w),
            _ => (c - w, c),
        }
    }
    fn member(&mut self, (lo, hi): (f64, f64)) -> f64 {
        match self.below(4) {
            0 => lo,
            1 => hi,
            _ => (lo + self.unit() * (hi - lo)).clamp(lo, hi),
        }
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

fn row_at<T: Decide>(row: &Row, mut x: impl FnMut((f64, f64)) -> T) -> (Pcurve<T>, (T, T), bool) {
    let [u, v] = row.ch.map(|[c, a, b, l]| Channel::Free {
        c: x(c),
        a: x(a),
        b: x(b),
        l: x(l),
    });
    let span = (x(row.span[0]), x(row.span[1]));
    (Pcurve::Harmonic { u, v }, span, row.plus)
}

fn lift_of<T: Decide>(rows: &[(Pcurve<T>, (T, T), bool)]) -> crate::pcurves::Lift<T> {
    crate::pcurves::Lift::stated_for_tests(
        rows.iter()
            .map(|(p, s, plus)| crate::pcurves::LiftedRow::stated_for_tests(p.clone(), *s, *plus))
            .collect(),
        Some(crate::joint::Winding::of([])),
    )
}

/// **No member of a random outline over a box parts from the side read**:
/// straight and round rows, walked both ways, joined by segments, spans
/// and coefficients wide, levels coinciding. Red on main.
#[test]
fn no_member_of_a_random_outline_parts_from_its_side() {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut sides, mut near, mut wide) = ([0usize; 2], 0usize, 0usize);
    for case in 0..FUZZ {
        let n = 2 + r.below(5);
        let widths: &[f64] = if case % 3 == 0 { &WIDTHS[..4] } else { &WIDTHS };
        let zero = (0.0, 0.0);
        let mut last: Option<[(f64, f64); 2]> = None;
        let rows: Vec<Row> = (0..n)
            .map(|_| {
                let from = match last {
                    Some(p) if r.below(2) == 0 => p,
                    _ => [r.wide(6, widths), r.wide(6, widths)],
                };
                if r.below(2) == 0 {
                    // A line; horizontal, vertical or of no length at times.
                    let mut l = [r.wide(4, widths), r.wide(4, widths)];
                    for x in &mut l {
                        if r.below(2) == 0 {
                            *x = (-x.1, -x.0);
                        }
                        if r.below(3) == 0 {
                            *x = zero;
                        }
                    }
                    last = Some([0, 1].map(|k| (from[k].0 + l[k].0, from[k].1 + l[k].1)));
                    let e = r.pick(&[0.0, 1e-12, 0.1]);
                    Row {
                        ch: [0, 1].map(|k| [from[k], zero, zero, l[k]]),
                        span: [(0.0, e), (1.0 - e, 1.0)],
                        plus: r.below(2) == 0,
                    }
                } else {
                    last = None;
                    let rad = r.wide(3, widths);
                    let e = r.pick(&[0.0, 1e-12, 0.1]);
                    let t0 = 0.5 * r.below(8) as f64 * core::f64::consts::FRAC_PI_2;
                    let t1 = t0 + (1 + r.below(8)) as f64 * core::f64::consts::FRAC_PI_4;
                    Row {
                        ch: [[from[0], rad, zero, zero], [from[1], zero, rad, zero]],
                        span: [(t0, t0 + e), (t1 - e, t1)],
                        plus: r.below(2) == 0,
                    }
                }
            })
            .collect();
        let qw = r.pick(&[0.0, 0.0, 1e-12, 0.1]);
        let q = [0, 1].map(|_| {
            let c = 0.5 * r.below(17) as f64 - 1.0;
            (c, c + qw)
        });
        let i = |(lo, hi): (f64, f64)| Interval::from_bounds(lo, hi);
        let boxed: Vec<_> = rows.iter().map(|row| row_at(row, i)).collect();
        let (lift, chart) = (lift_of(&boxed), plane::<Interval>());
        let outer = Outer::of(&lift, &chart, None);
        let inside = match outer.side(Point2::new(i(q[0]), i(q[1])), band()) {
            Side::Near(_) => {
                near += 1;
                continue;
            }
            Side::In => true,
            Side::Out => false,
        };
        sides[usize::from(inside)] += 1;
        wide += usize::from(
            rows.iter()
                .any(|w| w.ch.iter().flatten().any(|x| x.1 - x.0 > 0.05)),
        );
        for _ in 0..12 {
            let member: Vec<_> = rows
                .iter()
                .map(|row| row_at(row, |x| r.member(x)))
                .collect();
            let at = [r.member(q[0]), r.member(q[1])];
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
                "case {case}: read {inside}, member at {at:?} is {want}, {way} off"
            );
        }
    }
    println!("in {} out {} near {near} wide {wide}", sides[1], sides[0]);
    assert!(sides[1] > FUZZ / 100 && sides[0] > FUZZ / 100, "{sides:?}");
}

/// The cases a row draws. The review ran each row for forty seconds from
/// two more seeds.
const FUZZ: usize = 1_500;

/// **The same of a spline chain**: rational arcs whose nodes and weights
/// have width.
#[test]
fn no_member_of_a_random_spline_chain_parts_from_its_side() {
    use crate::spline_trim::Piece as Bezier;
    let mut r = Rng(0x2545_f491_4f6c_dd1d);
    let mut sides = [0usize; 2];
    for case in 0..FUZZ {
        let n = 2 + r.below(4);
        let widths: &[f64] = if case % 3 == 0 {
            &WIDTHS[..4]
        } else {
            &WIDTHS[..7]
        };
        let node = |r: &mut Rng| {
            let w = r.pick(&[0.5, 1.0, 2.0]);
            let e = r.pick(&[0.0, 1e-12, 0.05]);
            let [u, v] = [0, 1].map(|_| r.wide(6, widths));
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
        let qw = r.pick(&[0.0, 1e-12, 0.1, 0.5]);
        let c = [0, 1].map(|_| 0.5 * r.below(15) as f64 - 0.5);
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
            "ring_review",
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
        sides[usize::from(inside)] += 1;
        for _ in 0..8 {
            let at: Vec<[f64; 3]> = corners.iter().map(|h| h.map(|x| r.member(x))).collect();
            let q = [r.member(rect.u), r.member(rect.v)];
            let mut p = Vec::new();
            for (k, net) in nets.iter().enumerate() {
                let mut m: Vec<[f64; 3]> = net.iter().map(|h| h.map(|x| r.member(x))).collect();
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
                "case {case}: read {inside}, member at {q:?} is {want}, {way} off"
            );
        }
    }
    println!("in {} out {}", sides[1], sides[0]);
    assert!(sides[1] > FUZZ / 100 && sides[0] > FUZZ / 100, "{sides:?}");
}

/// **The deck read over a box is every member's**: rectangles and slanted
/// quadrilaterals on a unit torus-like chart closed in both channels,
/// astride the seam, their corners and the ring's point wide.
#[test]
fn no_member_parts_from_the_deck_its_box_reads() {
    use core::f64::consts::TAU;
    fn chart<T: Decide>() -> Surface<T> {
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
    fn deck<T: Decide>(
        c: &[Point2<T>],
        at: Point2<T>,
        turn: T,
    ) -> Result<(i32, i32), &'static str> {
        let surface = chart::<T>();
        let n = c.len();
        let pieces = (0..n)
            .map(|i| Piece::Segment(c[i], c[(i + 1) % n]))
            .collect();
        let period = Period::new(turn);
        Outer::from_pieces(pieces, &surface, Some(period))
            .place(at, [Some(period), Some(period)], band())
            .map(|d| (d.u, d.v))
            .map_err(|m| match m {
                RingMiss::NoShift => "none",
                RingMiss::Shifts => "two",
                RingMiss::Copies => "copies",
                RingMiss::Undecided(_) => "undecided",
            })
    }
    let mut r = Rng(0x0123_4567_89ab_cdef);
    let (mut placed, mut none) = (0usize, 0usize);
    for case in 0..FUZZ {
        let (w, h) = (1.0 + 4.0 * r.unit(), 1.0 + 4.0 * r.unit());
        let base = [
            r.pick(&[-w / 2.0, 0.0, TAU - w / 2.0]),
            r.pick(&[-h / 2.0, 0.0, TAU - h]),
        ];
        let widths = [0.0, 1e-15, 1e-3, 0.1];
        let c: Vec<[(f64, f64); 2]> = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
            .iter()
            .map(|&(u, v)| {
                [base[0] + u, base[1] + v].map(|x| {
                    let e = r.pick(&widths);
                    (x - e, x + e)
                })
            })
            .collect();
        let far = [0, 1].map(|_| TAU * (r.below(5) as f64 - 2.0));
        let at = [0, 1].map(|k| {
            let x = base[k] + r.pick(&[0.0, 0.2, 0.5, 0.8, 1.2]) * [w, h][k] + far[k];
            let e = r.pick(&widths);
            (x - e, x + e)
        });
        let i = |(lo, hi)| Interval::from_bounds(lo, hi);
        let corners: Vec<_> = c.iter().map(|p| Point2::new(i(p[0]), i(p[1]))).collect();
        let read = deck(&corners, Point2::new(i(at[0]), i(at[1])), Interval::tau());
        match read {
            Ok(_) => placed += 1,
            Err("none") => none += 1,
            Err("undecided") => continue,
            Err(other) => panic!("case {case}: {other}"),
        }
        for _ in 0..6 {
            let m: Vec<_> = c
                .iter()
                .map(|p| Point2::new(r.member(p[0]), r.member(p[1])))
                .collect();
            let q = Point2::new(r.member(at[0]), r.member(at[1]));
            assert_eq!(deck(&m, q, TAU), read, "case {case}");
        }
    }
    println!("placed {placed} none {none}");
    assert!(placed > FUZZ / 20 && none > FUZZ / 50, "{placed} {none}");
}

/// **At `Sym<Interval>` a clearance may be decided where the brackets
/// overlap**, the ends and the query moving with one parameter: the side
/// read is every member's still.
#[test]
fn no_member_parts_from_a_side_read_through_its_expression() {
    fn at<T: Real>(k: [f64; 3], h: T) -> T {
        T::from_f64(k[0]) + T::from_f64(k[1]) * h + T::from_f64(k[2]) * h * h
    }
    fn read<T: Decide>(c: &[[[f64; 3]; 2]], q: [[f64; 3]; 2], h: T) -> (Option<bool>, bool) {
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
        // Whether some whole piece is decided clear though its box's outer
        // ends meet the query's.
        let past = pieces.iter().any(|piece| {
            use crate::chain_parity::{ChainPiece, Gap, gap};
            let b = piece.boxed(q).unwrap();
            let rect = <Piece<'_, T> as ChainPiece<T>>::ray(q).rect;
            (0..2).any(|k| {
                let Gap::Read(g) = b.gap[k] else { panic!() };
                gap(rect[k], b.extent[k]) == 0.0
                    && matches!(
                        crate::validate::decide("ring_review", geom_core::Margin::of(g), band()),
                        Ok(geom_core::Sign::Positive)
                    )
            })
        });
        let side = match Outer::from_pieces(pieces, &chart, None).side(q, band()) {
            Side::In => Some(true),
            Side::Out => Some(false),
            Side::Near(_) => None,
        };
        (side, past)
    }
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let mut r = Rng(0xdead_beef_cafe_f00d);
    let (mut sides, mut past) = ([0usize; 2], 0usize);
    for case in 0..FUZZ / 10 {
        let k = |r: &mut Rng, m: &[f64]| [0.5 * r.below(13) as f64, r.pick(m), r.pick(m)];
        let moves = [0.0, 0.0, 1.0, -1.0, 2.0];
        let common = [
            [0.0, r.pick(&moves), r.pick(&moves)],
            [0.0, r.pick(&moves), r.pick(&moves)],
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
        let (lo, hi) = (r.pick(&[-1.0, 0.0, 0.5]), r.pick(&[0.6, 1.0, 2.0]));
        let (side, over) = with_session(budget, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("h"));
            let h = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
            read(&c, q, h)
        })
        .0;
        past += usize::from(over);
        let Some(inside) = side else { continue };
        sides[usize::from(inside)] += 1;
        for j in 0..=20 {
            let h = lo + (hi - lo) * f64::from(j) / 20.0;
            if let (Some(m), _) = read(&c, q, h) {
                assert_eq!(
                    m, inside,
                    "case {case}: h = {h} of [{lo}, {hi}], {c:?} at {q:?}"
                );
            }
        }
    }
    println!(
        "in {} out {}, decided past overlapping brackets {past}",
        sides[1], sides[0]
    );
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
        extent: [(f64, f64); 2],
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
                gap: [0, 1].map(|k| Gap::Bound(gap((q[k], q[k]), self.extent[k]))),
                extent: self.extent,
            })
        }
        fn ends(&self) -> ([f64; 2], [f64; 2]) {
            (self.ends[0], self.ends[1])
        }
        fn halves(&self) -> (Self, Self) {
            (self.clone(), self.clone())
        }
    }
    let nan = (f64::NAN, f64::NAN);
    // The bottom edge runs out past the query to `u = 20` and back, in
    // `v <= 1`; its ends are placed at `(0, 0)` and `(0, 3)`.
    let chain = [Blind {
        ends: [[0.0, 0.0], [0.0, 3.0]],
        extent: [nan, (0.0, 1.0)],
    }];
    let arm = InfSpeed::new(1.0);
    let side = ray_parity_as(
        "ring_review",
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
    fn read<T: Decide>(h: T) -> Side {
        let x = T::from_f64;
        let chart = plane::<T>();
        let c =
            [(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (0.0, 1.0)].map(|(u, v)| Point2::new(x(u), x(v)));
        let pieces = (0..4)
            .map(|i| Piece::Segment(c[i], c[(i + 1) % 4]))
            .collect();
        let u = x(0.1) + (h - h * h) - h * (T::one() - h);
        Outer::from_pieces(pieces, &chart, None).side(Point2::new(u, x(0.5)), band())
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
    let cone = Surface::Cone {
        frame,
        half_angle: geom::HalfAngle::fixture(i(0.4, 0.4)),
    };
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
        let outer = Outer::from_pieces(pieces, chart, v_turn);
        let place = |v: Interval| {
            let bracket = geom_core::k_stats::Bracket::open();
            let read = outer
                .place(Point2::new(i(4.5, 4.5), v), [Some(turn), v_turn], band())
                .map_err(|miss| {
                    miss.logged::<Interval>(
                        crate::entity::LoopKey::default(),
                        "ring_place_clear",
                        band(),
                    )
                });
            (read, bracket.finish().escalations)
        };
        let (read, _) = place(good);
        assert!(read.is_ok(), "{what}: {read:?}");
        let (read, log) = place(wide);
        assert!(read.is_err(), "{what}");
        let first = log.first().expect("on the record").source;
        println!("{what}: {first:?}");
        assert!(
            crate::clearance::sliver(&first).is_none(),
            "{what}: a sliver, which E6 never bisects: {first:?}"
        );
    }
}
