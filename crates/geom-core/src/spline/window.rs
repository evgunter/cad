//! **A curve's window, cut at its knots**: the one loop over the spans a
//! window meets ([`Knots::pieces_over`]), and each piece's Bernstein net
//! ([`KnotPiece::restrict`]).
//!
//! The two are two layers. A reader that wants the piece's homogeneous net
//! takes both. A reader with rows of its own (an origin for each piece, a
//! derivative's rows) takes the pieces and restricts them itself, and still
//! meets the same spans at the same ends.
//!
//! # Where a window is cut
//!
//! At each breakpoint strictly inside it, so:
//! - a window that ends at an interior knot has no piece of no width there;
//! - a window that is one point is one piece, on the span that starts there
//!   (the last span at the domain's end);
//! - a window that leaves the domain has no pieces: the span's polynomial
//!   past its knots is not the curve.

use super::knot_values::Knots;
use super::knots::Span;
use super::locate::SpanLocate;
use super::range::ParamRange;

/// **One piece of a curve's window**, inside one knot span's closure
/// ([`Knots::pieces_over`]).
#[derive(Clone, Copy, Debug)]
pub struct KnotPiece<'a, T> {
    span: Span<'a>,
    span_ends: (f64, f64),
    knots: &'a [T],
    ends: (f64, f64),
    held_ends: (T, T),
}

impl<T: SpanLocate> Knots<T> {
    /// **The pieces of the window from `lo` to `hi`**, one for each knot
    /// span it meets, in order, each end at one piece the start of the next
    /// (module docs, "Where a window is cut").
    ///
    /// Each end is its `f64` place and its value in the scalar, the two one
    /// parameter. An end on a breakpoint is that breakpoint's held value,
    /// whatever was given, so it moves as the knot does; any other is the
    /// value given.
    ///
    /// `None` where the ends are not in order or one is no number, where the
    /// window leaves the domain, and where a knot is wider than a point.
    pub fn pieces_over(&self, lo: (f64, T), hi: (f64, T)) -> Option<Vec<KnotPiece<'_, T>>> {
        let structure = self.is_point().then(|| self.structure_f64_interim())?;
        let range = ParamRange::new(lo.0, hi.0)?;
        let (a, b) = (range.start(), range.end());
        let (first, last) = structure.domain();
        if !(first <= a && b <= last) {
            return None;
        }
        // The knots strictly inside are one run of the sorted list, found by
        // bisection, so a part of a curve of many spans costs the spans it
        // meets.
        let knots = structure.knots();
        let from = knots.partition_point(|&k| k <= a);
        let to = knots.partition_point(|&k| k < b).max(from);
        let at =
            |(place, own): (f64, T)| (place, self.value_at(place).ok().flatten().unwrap_or(own));
        let mut cuts = vec![at(lo)];
        let mut next = from;
        for run in knots[from..to].chunk_by(|x, y| x == y) {
            cuts.push((run[0], self.values()[next]));
            next += run.len();
        }
        cuts.push(at(hi));
        cuts.windows(2)
            .map(|w| {
                let span = structure.span_at(w[0].0)?;
                Some(KnotPiece {
                    span,
                    span_ends: (*knots.get(span.index())?, *knots.get(span.index() + 1)?),
                    knots: self.values(),
                    ends: (w[0].0, w[1].0),
                    held_ends: (w[0].1, w[1].1),
                })
            })
            .collect()
    }
}

impl<'a, T: SpanLocate> KnotPiece<'a, T> {
    /// The knot span the piece lies in.
    pub fn span(&self) -> Span<'a> {
        self.span
    }

    /// The piece's ends, as places.
    pub fn ends(&self) -> (f64, f64) {
        self.ends
    }

    /// The piece's ends in the scalar: a breakpoint's held value, or the
    /// window's own.
    pub fn held_ends(&self) -> (T, T) {
        self.held_ends
    }

    /// The whole knot span the piece lies in, as a piece of its own.
    pub fn whole(&self) -> Self {
        // Indexing justified: a span's index and the one after it are knots
        // of the vector it was located on, which the held ones are beside.
        let at = self.span.index();
        Self {
            ends: self.span_ends,
            held_ends: (self.knots[at], self.knots[at + 1]),
            ..*self
        }
    }

    /// **The piece's homogeneous Bernstein net**: `homogeneous(i)` is the
    /// curve's control `i` as `(w·P, w)`, its weight last, and each channel
    /// is restricted by the scalar's own body
    /// ([`SpanLocate::restrict_windows`]).
    ///
    /// `None` where a weight of the net is not above zero for every value it
    /// stands for ([`SpanLocate::structure_positive`]; at `Interval` one
    /// that does not certify is refused too). So a net this answers may be
    /// divided by its weights, and the piece lies in the hull of the
    /// quotients.
    pub fn restrict<const N: usize>(
        &self,
        homogeneous: impl Fn(usize) -> [T; N],
    ) -> Option<Vec<[T; N]>> {
        let window: Vec<[T; N]> = self.span.window().map(homogeneous).collect();
        let lines: [Vec<T>; N] = core::array::from_fn(|c| window.iter().map(|h| h[c]).collect());
        let rows = T::restrict_windows(
            lines.each_ref().map(Vec::as_slice),
            self.span,
            self.knots,
            self.ends,
            self.held_ends,
        );
        let positive = rows.last()?.iter().all(|w| w.structure_positive());
        positive.then(|| {
            (0..=self.span.degree())
                .map(|k| core::array::from_fn(|c| rows[c][k]))
                .collect()
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use core::num::NonZeroUsize;

    use super::*;
    use crate::dual::Dual64;
    use crate::interval::Interval;
    use crate::interval::certification::Certification as _;
    use crate::scalar_map::Included;
    use crate::spline::KnotVector;
    use crate::spline::pieces::window_row;
    use crate::test_support::RawEnds as _;

    /// A clamped cubic vector with a double and a triple interior knot.
    fn kv() -> KnotVector {
        let knots = vec![
            0.0, 0.0, 0.0, 0.0, 0.25, 0.5, 0.5, 0.625, 0.75, 0.75, 0.75, 1.0, 1.0, 1.0, 1.0,
        ];
        KnotVector::clamped(knots, 3).unwrap()
    }

    fn ends(knots: &Knots<f64>, a: f64, b: f64) -> Option<Vec<(f64, f64)>> {
        let pieces = knots.pieces_over((a, a), (b, b))?;
        Some(pieces.iter().map(KnotPiece::ends).collect())
    }

    /// **A window's pieces are its cuts at every breakpoint inside it**,
    /// against a scan of the breakpoints, over every window between the
    /// knots, their middles and places past the domain, which have none. Each
    /// piece lies in its span.
    #[test]
    fn a_windows_pieces_are_the_scans() {
        let kv = kv();
        let knots = Knots::from(kv.clone());
        let breaks: Vec<f64> = kv.breakpoints().collect();
        let mut at = breaks.clone();
        at.extend(breaks.windows(2).map(|w| 0.5 * (w[0] + w[1])));
        at.extend([-0.1, 1.1]);
        let mut read = 0;
        for &a in &at {
            for &b in &at {
                let inside = 0.0 <= a && a <= b && b <= 1.0;
                let want = inside.then(|| {
                    let mut cuts = vec![a];
                    cuts.extend(breaks.iter().filter(|&&k| a < k && k < b));
                    cuts.push(b);
                    cuts.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()
                });
                assert_eq!(ends(&knots, a, b), want, "[{a}, {b}]");
                read += usize::from(inside);
                for piece in knots.pieces_over((a, a), (b, b)).into_iter().flatten() {
                    let span = piece.span().index();
                    let (lo, hi) = (kv.knots()[span], kv.knots()[span + 1]);
                    assert!(lo <= piece.ends().0 && piece.ends().1 <= hi, "[{a}, {b}]");
                }
            }
        }
        assert!(read > 60, "the table read {read} windows");
        assert_eq!(ends(&knots, f64::NAN, 0.5), None);
        assert_eq!(ends(&knots, 0.5, f64::NAN), None);
    }

    /// **The three edges of a window**: one that ends at an interior knot
    /// stops there, with no piece of no width after it; one point is one
    /// piece, at a knot, inside a span and at each end of the domain; and one
    /// an ulp past the domain has none.
    #[test]
    fn a_window_at_a_knot_at_a_point_and_past_the_domain() {
        let knots = Knots::from(kv());
        assert_eq!(ends(&knots, 0.1, 0.25), Some(vec![(0.1, 0.25)]));
        assert_eq!(ends(&knots, 0.25, 0.5), Some(vec![(0.25, 0.5)]));
        let index = |at: f64| {
            let pieces = knots.pieces_over((at, at), (at, at)).unwrap();
            assert_eq!(pieces.len(), 1, "the point {at}");
            assert_eq!(pieces[0].ends(), (at, at));
            pieces[0].span().index()
        };
        assert_eq!(
            [0.0, 0.1, 0.5, 0.75, 1.0].map(index),
            [3, 3, 6, 10, 10],
            "the span that starts at the point, or holds it"
        );
        assert_eq!(ends(&knots, 0.6, 1.0_f64.next_up()), None);
        assert_eq!(ends(&knots, 0.0_f64.next_down(), 0.6), None);
        assert_eq!(ends(&knots, 0.6, 0.5), None);
    }

    /// **An end on a breakpoint is that breakpoint's held value** and moves
    /// as it does, whatever value was given for it; any other end is the
    /// window's own.
    #[test]
    fn an_end_on_a_knot_moves_with_it() {
        let run = |x: f64, d: f64, m: usize| (Dual64::new(x, d), NonZeroUsize::new(m).unwrap());
        let knots = Knots::new(
            vec![run(0.0, 2.0, 3), run(0.5, 7.0, 1), run(1.0, 5.0, 3)],
            2,
        )
        .unwrap();
        let at = |x: f64, d: f64| (x, Dual64::new(x, d));
        let moves = |lo, hi| -> Vec<(f64, f64)> {
            let pieces = knots.pieces_over(lo, hi).unwrap();
            pieces
                .iter()
                .map(|p| (p.held_ends().0.deriv, p.held_ends().1.deriv))
                .collect()
        };
        assert_eq!(moves(at(0.25, 3.0), at(1.0, 0.0)), [(3.0, 7.0), (7.0, 5.0)]);
        assert_eq!(moves(at(0.0, 0.0), at(0.5, 0.0)), [(2.0, 7.0)]);
        assert_eq!(moves(at(0.5, 0.0), at(0.75, 1.0)), [(7.0, 1.0)]);
    }

    /// **A channel that is one constant on a span comes back as it**, to the
    /// bit and at every scalar, wherever the span is cut: a polynomial
    /// curve's weight, and a run of equal weights inside a rational one's.
    /// The premise is that the steps alone miss it. A coefficient that moves
    /// is no constant, so its tangent comes through.
    #[test]
    fn a_constant_weight_comes_back_as_it_was() {
        let w = 0.3;
        let knots = Knots::from(kv());
        let held: Knots<Interval> = knots.included();
        // Six equal weights, then others: the spans up to knot 5 read the
        // six alone.
        let weight = |i: usize| if i < 6 { w } else { 0.7 * i as f64 };
        let row = |i: usize| [(i * i) as f64, weight(i)];
        let mut missed = 0;
        let places = || (0..=20).map(|k| f64::from(k) * 0.025);
        for (a, b) in places().flat_map(|a| places().map(move |b| (a, b))) {
            if a > b {
                continue;
            }
            for piece in knots.pieces_over((a, a), (b, b)).unwrap() {
                let run = piece.span().window().all(|i| i < 6);
                let net = piece.restrict(row).unwrap();
                let whole = net.iter().all(|h| h[1].to_bits() == w.to_bits());
                assert!(whole || !run, "{:?}: {net:?}", piece.ends());
                let active: Vec<f64> = piece.span().window().map(weight).collect();
                let first = piece.span().first_control();
                let (span, ends, held) = (piece.span_ends, piece.ends(), piece.held_ends());
                let stepped = window_row(&active, piece.knots, first, span, ends, held);
                missed += usize::from(run && stepped.unwrap().iter().any(|x| *x != w));
            }
            let at = |x: f64| (x, Interval::point(x));
            for piece in held.pieces_over(at(a), at(b)).unwrap() {
                if piece.span().window().all(|i| i < 6) {
                    let net = piece.restrict(|i| row(i).map(Interval::point)).unwrap();
                    assert!(net.iter().all(|h| (h[1].lo(), h[1].hi()) == (w, w)));
                }
            }
        }
        assert!(missed > 20, "{missed} missed by the steps");

        let run = |x: f64| (Dual64::constant(x), NonZeroUsize::new(2).unwrap());
        let moving = Knots::new(vec![run(0.0), run(1.0)], 1).unwrap();
        let at = |x: f64| (x, Dual64::constant(x));
        let piece = moving.pieces_over(at(0.25), at(0.5)).unwrap()[0];
        let rows = piece.restrict(|i| [Dual64::new(w, i as f64), Dual64::constant(w)]);
        for (h, d) in rows.unwrap().iter().zip([0.25, 0.5]) {
            assert!((h[0].deriv - d).abs() < 1e-15, "{h:?}");
            assert_eq!((h[1].value, h[1].deriv), (w, 0.0));
        }
    }

    /// **A net with a weight not above zero is no net**, at `f64` and at
    /// `Interval`, where one that does not certify is refused too; and a
    /// piece whose own weights are all above zero is read whatever another
    /// piece's are.
    #[test]
    fn a_weight_that_is_not_positive_refuses_its_piece() {
        fn read<T: SpanLocate>(knots: &Knots<T>, weights: &[T]) -> Vec<bool> {
            let (a, b) = knots.domain();
            let (lo, hi) = (a.point_value().unwrap(), b.point_value().unwrap());
            let pieces = knots.pieces_over((lo, a), (hi, b)).unwrap();
            let net = |i: usize| [weights[i], weights[i]];
            pieces.iter().map(|p| p.restrict(net).is_some()).collect()
        }
        let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap());
        let held: Knots<Interval> = knots.included();
        for (bad, want) in [
            (1.0, [true, true]),
            (0.0, [true, false]),
            (-1.0, [true, false]),
            (f64::NAN, [true, false]),
        ] {
            let weights = [1.0, 1.0, bad];
            assert_eq!(read(&knots, &weights), want, "{bad} at f64");
            let lifted = weights.map(Interval::point);
            assert_eq!(read(&held, &lifted), want, "{bad} at Interval");
        }
        let one = Interval::point(1.0);
        let uncertified = Interval::from_bounds(-1.0, 1.0).sqrt() + one;
        assert!(uncertified.lo() > 0.0 && !uncertified.is_certified());
        assert_eq!(read(&held, &[one, one, uncertified]), [true, false]);
    }
}
