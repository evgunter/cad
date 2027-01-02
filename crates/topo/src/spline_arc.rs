//! **A spline edge of a planar loop, read on its own carrier** — the
//! boundary reading and the ray crossing count the in-plane walk
//! ([`super::containment`]) runs beside its conic and spiric rows, both
//! [`super::pieced_arc`]'s readings over the pieces below.
//!
//! **The pieces** are windows of the edge's parameter span, inside one
//! knot span each: the edge's span cut at the knots strictly inside it,
//! then halved. A piece's control net is its Bézier net, the scalar's
//! own restriction of the span's homogeneous coefficients
//! ([`geom_brep::pcurve_cache::projected::piece_controls`], over
//! [`geom_core::spline::SpanLocate::restrict_window`]: at `Interval` the
//! certified restriction), so no piece reads a refined knot vector or
//! another piece's net.
//!
//! **The net bounds its piece.** With positive weights the rational
//! Bézier piece lies in the convex hull of its control points `c_k`, so
//! in the ball about their bounding box's centre reaching the farthest
//! of them; and `c_0` is the piece's start point, a point of the arc.
//!
//! **The net crosses a line no fewer times than its piece.** Along a
//! line of unit normal `n` through `q`, the offset of the piece is
//! `s(t) = Σ B_k w_k s_k / Σ B_k w_k` with `s_k = (c_k − q)·n`: its sign
//! is the sign of the polynomial `Σ B_k w_k s_k`, whose roots in the
//! piece number at most the sign changes of `w_k s_k`, and so of `s_k`
//! (Descartes' rule in the Bernstein basis; variation diminishing). So
//! where every `s_k` has one sign the piece misses the line; and where
//! the `s_k` are strictly monotone, `s − c` has at most one sign change
//! for every `c`, so `s` is monotone across the piece and it crosses
//! the line exactly once if its two ends lie on opposite sides, and not
//! at all if on one.

use crate::containment::LoopRead;
use std::sync::Arc;

use geom_brep::pcurve_cache::projected::piece_controls;
use geom_core::bisect::{Step, bisect};
use geom_core::spline::ParamRange;
use geom_core::{Band, Decide, Margin, Point3, Sign, Vec3};

use crate::pieced_arc::{MAX_DEPTH, PieceBall, PiecedArc, PiecedCrossing, Ray};
use crate::validate::decide;

/// An arc of a spline.
pub(crate) struct SplineArc<T: geom_core::Real> {
    curve: Arc<geom::NurbsCurve3<T>>,
    /// The arc's window cut at the knots strictly inside it, in order.
    roots: Vec<Piece>,
    ends: [Point3<T>; 2],
}

/// A window `[a, b]`, `a < b`, inside one knot span.
#[derive(Clone, Copy)]
pub(crate) struct Piece {
    a: f64,
    b: f64,
    depth: u32,
}

impl<T: Decide> SplineArc<T> {
    /// The arc `(t0, t1)` of `curve`, or `None` where an end is no single
    /// point or the window is not forward.
    pub(crate) fn new(curve: &Arc<geom::NurbsCurve3<T>>, (t0, t1): (T, T)) -> Option<Self> {
        let (lo, hi) = (t0.point_value()?, t1.point_value()?);
        if lo >= hi {
            return None;
        }
        let pieces = curve.knot_values().pieces_over((lo, t0), (hi, t1))?;
        let root = |(a, b): (f64, f64)| Piece { a, b, depth: 0 };
        let roots = pieces.iter().map(|p| root(p.ends())).collect();
        Some(Self {
            curve: Arc::clone(curve),
            roots,
            ends: [curve.eval(t0), curve.eval(t1)],
        })
    }

    /// A piece's Bézier control points, one at least. `None` where the
    /// piece has no net that holds it
    /// ([`geom_brep::pcurve_cache::projected::piece_controls`]), which
    /// decides nothing of the piece.
    fn net(&self, p: &Piece) -> Option<Vec<Point3<T>>> {
        let Some(window) = ParamRange::new(p.a, p.b) else {
            unreachable!("a piece's window is ordered");
        };
        let controls = piece_controls(&self.curve, window)?;
        let points = controls.into_iter().map(|(c, _)| Point3::origin() + c);
        Some(points.collect())
    }

    /// **Whether the whole arc lies definitely short of `q` along the unit
    /// `up`**, on `row`: every piece's net, which holds the piece, decided
    /// so. A net's two ends are points of the arc, so one of them not
    /// decided short answers `false`, as does a piece still unread at the
    /// depth or the budget, or one with no net. `false` is no
    /// refusal and claims nothing: the arc may run there. So which of them
    /// it was is not said.
    pub(crate) fn short_of_as<N: geom_core::decision::Names>(
        &self,
        row: N,
        q: Point3<T>,
        up: Vec3<T>,
        band: Band,
    ) -> bool {
        let short = |points: &[Point3<T>]| {
            let past = points.iter().map(|c| (*c - q).dot(up));
            all_as(row, past, Sign::Negative, band)
        };
        let walk = bisect(self.roots.iter().copied(), |p| {
            let Some(net) = self.net(&p) else {
                return Step::Stop(());
            };
            let ends_short = matches!(net[..], [first, .., last] if short(&[first, last]));
            if ends_short && short(&net) {
                return Step::Settled;
            }
            if !ends_short || p.depth >= MAX_DEPTH {
                return Step::Stop(());
            }
            Step::Halve(self.halves(p))
        });
        matches!(walk, Ok(None))
    }
}

impl<T: Decide> PiecedArc<T> for SplineArc<T> {
    type Piece = Piece;

    fn ends(&self) -> [Point3<T>; 2] {
        self.ends
    }

    fn roots(&self) -> Vec<Piece> {
        self.roots.clone()
    }

    fn depth(piece: &Piece) -> u32 {
        piece.depth
    }

    fn halves(&self, p: Piece) -> [Piece; 2] {
        let m = geom::mid_param(p.a, p.b);
        let depth = p.depth + 1;
        [Piece { b: m, depth, ..p }, Piece { a: m, depth, ..p }]
    }

    /// The ball about the net's bounding box's centre, reaching the
    /// farthest control point, and the arc's point at the window's
    /// middle. A piece with no net has a ball of poison, which decides
    /// nothing.
    fn ball(&self, p: &Piece) -> PieceBall<T> {
        let m = geom::mid_param(p.a, p.b);
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
        //   place: a spline piece's middle parameter, a point the halving chose
        let on = self.curve.eval(T::from_f64(m));
        let Some(net) = self.net(p) else {
            return PieceBall {
                center: on,
                reach: geom_core::spline::poison_from(on.x),
                on,
                at: Some(m),
            };
        };
        let (lo, hi) = net
            .iter()
            .fold((net[0], net[0]), |(lo, hi), &c| (lo.min(c), hi.max(c)));
        let center = lo.mid(hi);
        let reach = net
            .iter()
            .fold(T::zero(), |r, c| r.max((*c - center).norm()));
        PieceBall {
            center,
            reach,
            on,
            at: Some(m),
        }
    }
}

impl<T: Decide> PiecedCrossing<T> for SplineArc<T> {
    /// Settled when every control point lies definitely on one side of
    /// the ray line, or definitely behind `q` along `d`: no crossing.
    /// Or when the control points' offsets `s_k` from the ray line are
    /// definitely strictly monotone with both ends' definitely signed
    /// (the module docs): same signs, no crossing; opposite, exactly
    /// one, counted when every control point lies definitely ahead of
    /// `q` along `d`. A piece with no net does not settle.
    fn cross(&self, p: &Piece, Ray { q, d, side }: Ray<T>, band: Band) -> Option<usize> {
        let net = self.net(p)?;
        let offsets: Vec<T> = net.iter().map(|c| (*c - q).dot(side)).collect();
        let along = || net.iter().map(|c| (*c - q).dot(d));
        let offset = || offsets.iter().copied();
        if all_as(LoopRead::SplineSide, offset(), Sign::Positive, band)
            || all_as(LoopRead::SplineSide, offset(), Sign::Negative, band)
            || all_as(LoopRead::SplineAdvance, along(), Sign::Negative, band)
        {
            return Some(0);
        }
        let ends = [offsets[0], offsets[offsets.len() - 1]]
            .map(|s| decide(LoopRead::SplineSide, Margin::of(s), band));
        let [
            Ok(a @ (Sign::Positive | Sign::Negative)),
            Ok(z @ (Sign::Positive | Sign::Negative)),
        ] = ends
        else {
            return None;
        };
        let steps = || offsets.windows(2).map(|w| w[1] - w[0]);
        let monotone = all_as(LoopRead::SplineTurn, steps(), Sign::Positive, band)
            || all_as(LoopRead::SplineTurn, steps(), Sign::Negative, band);
        if !monotone {
            return None;
        }
        if a == z {
            return Some(0);
        }
        all_as(LoopRead::SplineAdvance, along(), Sign::Positive, band).then_some(1)
    }
}

/// Whether every margin of `xs` decides `sign` on `row`, read in order
/// to the first that does not.
fn all_as<N: geom_core::decision::Names, T: Decide>(
    row: N,
    xs: impl IntoIterator<Item = T>,
    sign: Sign,
    band: Band,
) -> bool {
    xs.into_iter()
        .all(|x| decide(row, Margin::of(x), band).is_ok_and(|s| s == sign))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::pieced_arc::{ArcHit, ArcRows};
    use geom_core::{Interval, Tol};

    const ROWS: ArcRows<crate::rows::TestRead> = crate::rows::TEST_SPLINE_ARC;

    /// The plane the curve lies in, `z = 0.7`.
    const Z: f64 = 0.7;

    /// A rational cubic over three knot spans, `t ∈ [0, 1]` with interior
    /// knots `0.4` and `0.7`, in the plane `z = 0.7`: two bumps over the
    /// `x` axis, peaking near `y = 1.89` and `2.4` with a dip to `1.52`
    /// between them, above `y = 0` but at its ends; `x` grows along it.
    fn wave() -> geom::NurbsCurve3<f64> {
        let p = |x, y| Point3::new(x, y, Z);
        geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 0.4, 0.7, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap(),
            vec![
                p(0.0, 0.0),
                p(1.0, 2.5),
                p(2.0, -0.6),
                p(3.0, 3.0),
                p(4.0, 1.5),
                p(5.0, 0.0),
            ],
            vec![1.0, 2.0, 0.7, 1.5, 1.0, 1.0],
        )
        .unwrap()
    }

    fn arc<T: Decide>((t0, t1): (f64, f64)) -> SplineArc<T> {
        let f = T::from_f64;
        SplineArc::new(&Arc::new(wave().fixture_at(f)), (f(t0), f(t1))).expect("a forward span")
    }

    fn at(t: f64) -> (f64, f64) {
        let p = wave().eval(t);
        (p.x, p.y)
    }

    /// **A piece whose net refuses decides nothing**: its ball has no
    /// reach, its crossing is unsettled, and its arc is shown short of no
    /// height. A curve may hold the least positive `f64` as a weight, and
    /// half of it is zero, so a piece that ends at its span's middle has no
    /// net where the weights are not one constant, which is not halved. Red where a refused net reads as an empty one, which misses every
    /// ray and is short of every height.
    #[test]
    fn a_piece_with_no_net_decides_nothing() {
        let least = f64::from_bits(1);
        let curve = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            [0.0, 0.5, 1.0].map(|x| Point3::new(x, 0.0, Z)).to_vec(),
            vec![least, least, 2.0 * least],
        )
        .unwrap();
        let arc = SplineArc::new(&Arc::new(curve), (0.0, 0.5)).unwrap();
        let piece = arc.roots[0];
        assert!(arc.net(&piece).is_none(), "the premise");
        let band = Band::linear(Tol::witness()).unwrap();
        let q = Point3::new(0.5, 5.0, Z);
        assert!(arc.ball(&piece).reach.is_nan());
        let (d, side) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(-1.0, 0.0, 0.0));
        assert_eq!(arc.cross(&piece, Ray { q, d, side }, band), None);
        assert!(!arc.short_of_as(ROWS.clear(), q, d, band));
    }

    /// The arc of a polyline through `points`, a knot span an edge.
    fn polyline<T: Decide>(points: &[(f64, f64)]) -> SplineArc<T> {
        let n = points.len();
        let last = (n - 1) as f64;
        let mut knots = vec![0.0];
        knots.extend((0..n).map(|i| i as f64 / last));
        knots.push(1.0);
        let curve = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 1).unwrap(),
            points.iter().map(|&(x, y)| Point3::new(x, y, Z)).collect(),
            vec![1.0; n],
        )
        .unwrap();
        let f = T::from_f64;
        SplineArc::new(&Arc::new(curve.fixture_at(f)), (f(0.0), f(1.0))).expect("a forward span")
    }

    /// **An arc of more spans than a walk's budget is read as any other**: a
    /// half circle of 6,000 chords, a point off it and one on it placed, a
    /// ray's one crossing counted, and a height over it read as past it. The
    /// spans are the walks' input, which their budget does not count
    /// ([`geom_core::bisect::Budget::past`]).
    fn an_arc_of_many_spans_is_read<T: Decide>(lane: &str) {
        let band = Band::linear(Tol::witness()).unwrap();
        let points: Vec<(f64, f64)> = (0..=6_000)
            .map(|i| (core::f64::consts::PI * f64::from(i) / 6_000.0).sin_cos())
            .map(|(y, x)| (x, y))
            .collect();
        assert!(points.len() > geom_core::bisect::PIECE_BUDGET);
        let k = polyline::<T>(&points);
        let f = T::from_f64;
        let at = |x: f64, y: f64| Point3::new(f(x), f(y), f(Z));
        assert_eq!(
            k.contact(at(0.1, 0.2), ROWS, band),
            Ok(ArcHit::Off),
            "{lane}"
        );
        assert_eq!(
            k.contact(at(40.0, 9.0), ROWS, band),
            Ok(ArcHit::Off),
            "{lane}"
        );
        // The chord's middle: the last span but a tenth of them.
        let ((x0, y0), (x1, y1)) = (points[5_400], points[5_401]);
        let on = k.contact(at((x0 + x1) / 2.0, (y0 + y1) / 2.0), ROWS, band);
        assert!(matches!(on, Ok(ArcHit::On(_))), "{lane}: {on:?}");
        let (d, side) = (
            Vec3::new(f(0.6), f(0.8), f(0.0)),
            Vec3::new(f(-0.8), f(0.6), f(0.0)),
        );
        assert_eq!(k.crossings(at(0.1, 0.2), d, side, band), Some(1), "{lane}");
        let up = Vec3::new(f(0.0), f(1.0), f(0.0));
        assert!(
            k.short_of_as(ROWS.clear(), at(0.0, 1.1), up, band),
            "{lane}"
        );
        assert!(
            !k.short_of_as(ROWS.clear(), at(0.0, 0.9), up, band),
            "{lane}"
        );
    }

    #[test]
    fn an_arc_of_many_spans_is_read_at_f64() {
        an_arc_of_many_spans_is_read::<f64>("f64");
    }

    #[test]
    fn an_arc_of_many_spans_is_read_at_interval() {
        an_arc_of_many_spans_is_read::<Interval>("interval");
    }

    /// **The halving still ends**: an arc run to and fro over one segment a
    /// thousand times, ten times the band's top from the point and over a
    /// third of the segment, where no halving cuts it. Every span has to be
    /// halved some way before it clears, more pieces in all than the budget,
    /// so the walk refuses by its limit; the same arc run ten times is read
    /// off.
    #[test]
    fn an_arc_whose_halving_outruns_the_budget_refuses() {
        let band = Band::linear(Tol::witness()).unwrap();
        let fro = |spans: u32| -> Vec<(f64, f64)> {
            (0..=spans)
                .map(|i| (if i % 2 == 0 { -0.1 } else { 0.2 }, 10.0 * band.escalate()))
                .collect()
        };
        let q = Point3::new(0.0, 0.0, Z);
        let read = |spans| polyline::<f64>(&fro(spans)).contact(q, ROWS, band);
        assert_eq!(read(10), Ok(ArcHit::Off));
        assert_eq!(read(1_000), Err(crate::pieced_arc::ArcRefusal::Unsettled));
    }

    /// **[`SplineArc::short_of_as`] reads the highest point of the arc, not
    /// its ends**: a height `1e-3` over the sampled maximum is past the
    /// arc and one `1e-3` under it is not, and the same downward with the
    /// minimum, over windows whose highest point is on a knot, inside a
    /// span clear of its ends, and at an end.
    fn short_of_reads_the_whole_arc<T: Decide>(lane: &str) {
        let band = Band::linear(Tol::witness()).unwrap();
        let f = T::from_f64;
        for (t0, t1) in [(0.0, 1.0), (0.05, 0.35), (0.1, 0.7), (0.0, 0.1)] {
            let k = arc::<T>((t0, t1));
            let ys: Vec<f64> = (0..=5_000)
                .map(|i| at(t0 + (t1 - t0) * f64::from(i) / 5_000.0).1)
                .collect();
            let top = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let low = ys.iter().copied().fold(f64::INFINITY, f64::min);
            for (y, up, want) in [
                (top + 1e-3, 1.0, true),
                (top - 1e-3, 1.0, false),
                (low - 1e-3, -1.0, true),
                (low + 1e-3, -1.0, false),
            ] {
                let q = Point3::new(f(9.0), f(y), f(-3.0));
                let up = Vec3::new(f(0.0), f(up), f(0.0));
                assert_eq!(
                    k.short_of_as(ROWS.clear(), q, up, band),
                    want,
                    "{lane} {t0}–{t1} at y = {y}"
                );
            }
        }
    }

    #[test]
    fn short_of_reads_the_whole_arc_at_f64() {
        short_of_reads_the_whole_arc::<f64>("f64");
    }

    #[test]
    fn short_of_reads_the_whole_arc_at_interval() {
        short_of_reads_the_whole_arc::<Interval>("interval");
    }

    /// **An arc whose nearest point is not decided short is not short**
    /// ([`SplineArc::short_of_as`]): the arc rises to its end, and `q`
    /// stands over that end by twice the band's top, midway between its two
    /// thresholds, and by half its zero. Only the first is decided. Red
    /// where an undecided margin counts as short.
    fn short_of_never_reads_the_band_as_short<T: Decide>(lane: &str) {
        let band = Band::linear(Tol::witness()).unwrap();
        let (zero, top) = (band.zero(), band.escalate());
        let f = T::from_f64;
        let (t0, t1) = (0.0, 0.1);
        let k = arc::<T>((t0, t1));
        for (gap, want) in [
            (2.0 * top, true),
            (0.5 * (zero + top), false),
            (0.5 * zero, false),
        ] {
            let q = Point3::new(f(9.0), f(at(t1).1 + gap), f(-3.0));
            let up = Vec3::new(f(0.0), f(1.0), f(0.0));
            assert_eq!(
                k.short_of_as(ROWS.clear(), q, up, band),
                want,
                "{lane}: {gap} over the arc's end"
            );
        }
    }

    #[test]
    fn short_of_never_reads_the_band_as_short_at_f64() {
        short_of_never_reads_the_band_as_short::<f64>("f64");
    }

    #[test]
    fn short_of_never_reads_the_band_as_short_at_interval() {
        short_of_never_reads_the_band_as_short::<Interval>("interval");
    }

    /// **The arc closed by its chord, read by the row, against the
    /// region sampled densely** — the whole arc, a window of it that
    /// starts and ends inside spans and runs across both knots, one that
    /// ends on a knot and one that starts on one, whose pieces are none
    /// of them a point. Every
    /// grid point further than `1e-3` from the sampled boundary is
    /// definitely off the arc, and its ray along a fixed generic
    /// direction crosses the arc a certified number of times whose
    /// parity with the chord's is the sampled region. Most of the grid
    /// lies inside the ball holding the control net. On the arc it is
    /// on; at an end, the end; between the band's two thresholds off the
    /// arc, it refuses.
    fn the_row_reads_the_arcs_region<T: Decide>(lane: &str) {
        let band = Band::linear(Tol::witness()).unwrap();
        let f = T::from_f64;
        for (t0, t1) in [(0.0, 1.0), (0.1, 0.9), (0.1, 0.7), (0.4, 1.0)] {
            let k = arc::<T>((t0, t1));
            assert!(
                k.roots().iter().all(|p| p.a < p.b),
                "{lane} {t0}–{t1}: no root piece is a point, a knot end included"
            );
            let n = 20_000;
            let mut boundary: Vec<(f64, f64)> = (0..=n)
                .map(|i| at(t0 + (t1 - t0) * f64::from(i) / f64::from(n)))
                .collect();
            boundary.push(at(t0));
            let truth = |(x, y): (f64, f64)| -> (bool, f64) {
                let mut inside = false;
                let mut gap = f64::INFINITY;
                for w in boundary.windows(2) {
                    let ((ax, ay), (bx, by)) = (w[0], w[1]);
                    if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax) {
                        inside = !inside;
                    }
                    let (dx, dy) = (bx - ax, by - ay);
                    let s = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                    gap = gap.min((x - ax - s * dx).hypot(y - ay - s * dy));
                }
                (inside, gap)
            };
            let (a, b) = (at(t0), at(t1));
            let angle = 0.7_f64;
            let (dx, dy) = (angle.cos(), angle.sin());
            let point = |(x, y): (f64, f64)| Point3::new(f(x), f(y), f(Z));
            let d = Vec3::new(f(dx), f(dy), f(0.0));
            let side = Vec3::new(f(0.0), f(0.0), f(1.0)).cross(d);
            let (mut asked, mut inside) = (0, 0);
            for i in 0..=30 {
                for j in 0..=24 {
                    let q = (
                        -0.5 + 6.0 * f64::from(i) / 30.0,
                        -0.5 + 3.0 * f64::from(j) / 24.0,
                    );
                    let (want, gap) = truth(q);
                    if gap < 1e-3 {
                        continue;
                    }
                    asked += 1;
                    inside += usize::from(want);
                    assert_eq!(
                        k.contact(point(q), ROWS, band),
                        Ok(ArcHit::Off),
                        "{lane} {t0}–{t1} {q:?}: off the arc"
                    );
                    // The chord's crossing, in closed form.
                    let cross = |(px, py): (f64, f64)| (px - q.0) * dy - (py - q.1) * dx;
                    let chord = if (cross(a) > 0.0) == (cross(b) > 0.0) {
                        0
                    } else {
                        let s = cross(a) / (cross(a) - cross(b));
                        let (hx, hy) = (a.0 + s * (b.0 - a.0), a.1 + s * (b.1 - a.1));
                        usize::from((hx - q.0) * dx + (hy - q.1) * dy > 0.0)
                    };
                    let Some(count) = k.crossings(point(q), d, side, band) else {
                        panic!("{lane} {t0}–{t1} {q:?}: the ray was abandoned");
                    };
                    assert_eq!(
                        (count + chord) % 2 == 1,
                        want,
                        "{lane} {t0}–{t1} {q:?}: {count} arc crossings"
                    );
                }
            }
            assert!(
                asked >= 500 && inside >= 20 && asked - inside >= 300,
                "{lane} {t0}–{t1}: not vacuous ({asked} asked, {inside} inside)"
            );
            let mid = point(at(0.5 * (t0 + t1) + 0.013));
            assert!(
                matches!(k.contact(mid, ROWS, band), Ok(ArcHit::On(_))),
                "{lane} {t0}–{t1}: on the arc"
            );
            assert_eq!(
                k.contact(point(b), ROWS, band),
                Ok(ArcHit::End),
                "{lane} {t0}–{t1}: at its end"
            );
            // Off a point of the arc along its normal, in the band.
            let t = 0.5 * (t0 + t1);
            let (on, tangent) = (at(t), wave().deriv(t).normalize());
            let off = 0.5 * (band.zero() + band.escalate());
            let in_band = (on.0 - tangent.y * off, on.1 + tangent.x * off);
            assert!(
                k.contact(point(in_band), ROWS, band).is_err(),
                "{lane} {t0}–{t1}: in the band of the arc, the reading refuses"
            );
        }
    }

    #[test]
    fn the_row_reads_the_arcs_region_at_f64() {
        the_row_reads_the_arcs_region::<f64>("f64");
    }

    #[test]
    fn the_row_reads_the_arcs_region_at_interval() {
        the_row_reads_the_arcs_region::<Interval>("Interval");
    }

    /// **The count is the number of crossings, not just its parity.** A
    /// ray along `+x` at height `h` from left of the wave crosses it as
    /// often as `y(t) − h` changes sign along it, sampled: four times
    /// through both bumps, twice through the taller one alone, never
    /// above both; from under the dip, once.
    fn the_count_is_exact<T: Decide>(lane: &str) {
        let band = Band::linear(Tol::witness()).unwrap();
        let f = T::from_f64;
        let k = arc::<T>((0.0, 1.0));
        let d = Vec3::new(f(1.0), f(0.0), f(0.0));
        let side = Vec3::new(f(0.0), f(0.0), f(1.0)).cross(d);
        let samples: Vec<(f64, f64)> = (0..=20_000).map(|i| at(f64::from(i) / 2e4)).collect();
        let mut seen = Vec::new();
        for (x, h) in [
            (-1.0, 1.7),
            (-1.0, 2.0),
            (-1.0, 3.0),
            (2.0, 1.0),
            (6.0, 1.0),
        ] {
            let want = samples
                .windows(2)
                .filter(|w| (w[0].1 > h) != (w[1].1 > h) && w[1].0 > x)
                .count();
            let q = Point3::new(f(x), f(h), f(Z));
            assert_eq!(
                k.crossings(q, d, side, band),
                Some(want),
                "{lane} from ({x}, {h})"
            );
            seen.push(want);
        }
        assert_eq!(seen, [4, 2, 0, 1, 0], "{lane}: the rows reach every count");
    }

    #[test]
    fn the_count_is_exact_at_f64() {
        the_count_is_exact::<f64>("f64");
    }

    #[test]
    fn the_count_is_exact_at_interval() {
        the_count_is_exact::<Interval>("Interval");
    }

    /// **A point of the arc reads on it, and a point within the band of
    /// it never reads off it.** Along the wave at parameters nobody
    /// chose, its own point reads `On` (or `End`), never refusing; and a
    /// point off it along its normal by a fraction of the band's
    /// coincidence threshold, or short of its escalation threshold,
    /// reads anything but `Off`, on either side.
    fn the_band_is_never_read_off<T: Decide>(lane: &str, samples: u32) {
        let band = Band::linear(Tol::witness()).unwrap();
        let f = T::from_f64;
        let k = arc::<T>((0.0, 1.0));
        let point = |(x, y): (f64, f64)| Point3::new(f(x), f(y), f(Z));
        for i in 1..samples {
            let t = f64::from(i) / f64::from(samples) + 3.1e-5;
            let (x, y) = at(t);
            assert!(
                matches!(
                    k.contact(point((x, y)), ROWS, band),
                    Ok(ArcHit::On(_) | ArcHit::End)
                ),
                "{lane} t {t}: the arc's own point is on it"
            );
            let n = wave().deriv(t).normalize();
            for frac in [0.2, 0.9, 1.5, 0.95 * band.escalate() / band.zero()] {
                for sign in [-1.0, 1.0] {
                    let dl = sign * frac * band.zero();
                    assert_ne!(
                        k.contact(point((x - n.y * dl, y + n.x * dl)), ROWS, band),
                        Ok(ArcHit::Off),
                        "{lane} t {t}: {dl:e} off the arc is not off it"
                    );
                }
            }
        }
    }

    /// **A point nearer the arc than the coincidence threshold reads `On`,
    /// however near the threshold**, at whatever parameter its foot has: at
    /// 0.997 of it the arc is within the threshold over a twelfth of it
    /// either way, far less than the shortest piece the band alone would
    /// halve to. Past the threshold and short of the escalation it refuses.
    ///
    /// Red with the halving stopped at the band.
    #[test]
    fn a_point_just_within_the_band_reads_on_wherever_its_foot_falls() {
        let band = Band::linear(Tol::witness()).unwrap();
        let k = arc::<f64>((0.0, 1.0));
        for i in 1..200 {
            let t = f64::from(i) / 200.0 + 3.1e-5;
            let (x, y) = at(t);
            let n = wave().deriv(t).normalize();
            let off = |frac: f64| {
                let dl = frac * band.zero();
                k.contact(Point3::new(x - n.y * dl, y + n.x * dl, Z), ROWS, band)
            };
            for frac in [0.9, -0.97, 0.997, -0.997] {
                let read = off(frac);
                assert!(
                    matches!(read, Ok(ArcHit::On(_))),
                    "t {t}, {frac} of the threshold: {read:?}"
                );
            }
            for frac in [1.01, -1.5] {
                let read = off(frac);
                assert!(
                    matches!(read, Err(crate::pieced_arc::ArcRefusal::Escalated(_))),
                    "t {t}, {frac} of the threshold: {read:?}"
                );
            }
        }
    }

    /// An arc that counts the pieces read of it.
    struct Counted<T: Decide>(SplineArc<T>, core::cell::Cell<usize>);

    impl<T: Decide> Counted<T> {
        fn read(arc: SplineArc<T>, q: Point3<T>, band: Band) -> (Walked, usize) {
            let counted = Self(arc, core::cell::Cell::new(0));
            let read = counted.contact(q, ROWS, band);
            (read, counted.1.get())
        }
    }

    type Walked = Result<ArcHit, crate::pieced_arc::ArcRefusal>;

    impl<T: Decide> PiecedArc<T> for Counted<T> {
        type Piece = Piece;
        fn ends(&self) -> [Point3<T>; 2] {
            self.0.ends()
        }
        fn roots(&self) -> Vec<Piece> {
            self.0.roots()
        }
        fn depth(piece: &Piece) -> u32 {
            SplineArc::<T>::depth(piece)
        }
        fn halves(&self, piece: Piece) -> [Piece; 2] {
            self.0.halves(piece)
        }
        fn ball(&self, piece: &Piece) -> PieceBall<T> {
            self.1.set(self.1.get() + 1);
            self.0.ball(piece)
        }
    }

    /// **A straight run reads `On` to within a part in 1e5 of the coincidence
    /// threshold, wherever along it the point stands.** Red with
    /// [`crate::pieced_arc`]'s `FINEST` at 1/64 or coarser.
    #[test]
    fn a_straight_run_a_hair_within_the_threshold_reads_on() {
        let band = Band::linear(Tol::witness()).unwrap();
        let off = band.zero() * (1.0 - 1.0e-5);
        for i in 0..50 {
            let k = polyline::<f64>(&[(-0.31 - 0.007 * f64::from(i), off), (0.2, off)]);
            let read = k.contact(Point3::new(0.0, 0.0, Z), ROWS, band);
            assert!(matches!(read, Ok(ArcHit::On(_))), "run {i}: {read:?}");
        }
    }

    /// **A point at the coincidence threshold itself is refused in band, for
    /// a few hundred pieces**: a straight run whose nearest point stands past
    /// the threshold by a part in 1e12, over enough of it that no halving
    /// would clear it. Red at 1e-9 and at the least ε with
    /// [`crate::pieced_arc`]'s `FINEST` at a quarter of what it is; at 1e-6
    /// that reads 491 pieces, within the row's bound.
    #[test]
    fn a_point_at_the_threshold_refuses_in_band() {
        let band = Band::linear(Tol::witness()).unwrap();
        let off = band.zero() * (1.0 + 1.0e-12);
        let k = polyline::<f64>(&[(-0.31, off), (0.2, off)]);
        let (read, pieces) = Counted::read(k, Point3::new(0.0, 0.0, Z), band);
        assert!(
            matches!(read, Err(crate::pieced_arc::ArcRefusal::Escalated(_))),
            "{read:?}"
        );
        assert!(pieces <= 512, "{pieces} pieces");
    }

    /// **Over a box the halving stops where it gains nothing.** A hundred
    /// metres out a coordinate's own width is past the finest length at the
    /// least ε, and no piece is ever shown to be that short. A point a
    /// hundredth of ε within the threshold of a curved arc is read or
    /// refused there for a few hundred pieces too, and one a tenth within
    /// reads `On`. Red at the least ε, each arc's walk past its budget, with
    /// a halving that stops only at a piece shown shorter than
    /// [`crate::pieced_arc`]'s `FINEST`; at 1e-6 and 1e-9 no width is past
    /// it, and that stop reads as this one.
    #[test]
    fn a_box_far_out_is_not_halved_past_its_own_width() {
        let band = Band::linear(Tol::witness()).unwrap();
        let f = <Interval as geom_core::Real>::from_f64;
        for (rise, t) in [(0.1, 0.21), (0.2, 0.21), (0.3, 0.61)] {
            let arc = geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                [(99.7, 0.0), (100.0, rise), (100.3, 0.0)]
                    .map(|(x, y)| Point3::new(x, y, Z))
                    .to_vec(),
                vec![1.0; 3],
            )
            .unwrap();
            let (p, along) = (arc.eval(t), arc.deriv(t).normalize());
            let lifted = Arc::new(arc.fixture_at(f));
            for frac in [0.9, 0.99] {
                let off = frac * band.zero();
                let q = Point3::new(f(p.x - along.y * off), f(p.y + along.x * off), f(Z));
                let k = SplineArc::new(&lifted, (f(0.0), f(1.0))).expect("a forward span");
                let (read, pieces) = Counted::read(k, q, band);
                assert!(
                    pieces <= 512,
                    "rise {rise}, {frac}: {pieces} pieces, {read:?}"
                );
                assert!(
                    matches!(read, Ok(ArcHit::On(_))) || (frac > 0.9 && read != Ok(ArcHit::Off)),
                    "rise {rise}, {frac}: {read:?}"
                );
            }
        }
    }

    #[test]
    fn the_band_is_never_read_off_at_f64() {
        the_band_is_never_read_off::<f64>("f64", 200);
    }

    #[test]
    fn the_band_is_never_read_off_at_interval() {
        the_band_is_never_read_off::<Interval>("Interval", 40);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod fuzz;
