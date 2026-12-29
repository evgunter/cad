//! **A spline's speeds, held with it by knot span**: the table that
//! [`NurbsCurve3::length_upper_bound`], `span_speed_upper_bounds`,
//! `speed_upper_bound` and `speed_lower_bound` read, each span's cell
//! filled on its first read, and the sharing of cells between a curve and
//! a cut of it ([`NurbsCurve3::sharing_speeds`]).
//!
//! **What is held is a curve's own cells at one scalar**: a value and its
//! clones cut a span at most once, outside a symbolic session. A curve
//! built anew on the same net, and the same curve at another scalar (its
//! brackets, its projection), hold cells of their own.

use geom_core::SpanLocate;
use std::sync::{Arc, OnceLock};

use super::{NurbsCurve3, proved_below, spans_met};
use crate::memo::session_memo;

/// One knot span's speed pieces, read, in piece order: each piece's
/// [`geom_core::spline::QuotientPiece::sup_norm`] and its
/// [`geom_core::spline::QuotientPiece::inf_norm`]. Both are taken where the pieces
/// are cut, since the cut is most of the cost of either.
#[derive(Clone)]
pub(super) struct SpanSpeeds<T> {
    pub(super) sups: Arc<[T]>,
    pub(super) infs: Arc<[T]>,
}

/// **A knot span's cell in the table of speeds**: its [`SpanSpeeds`], or
/// `None` where the statement refuses it. An answer is a function of the
/// span's own window of knots, control points and weights and of the arm
/// (rational or not), so curves that agree on those bit for bit may hold
/// one cell ([`NurbsCurve3::sharing_speeds`]).
pub(super) type SpeedCell<T> = Arc<OnceLock<Option<SpanSpeeds<T>>>>;

/// **A spline's speeds by span**, each cell filled on its own first read,
/// so a reader of a few spans of a long net costs those spans.
pub(super) struct SpeedSpans<T> {
    /// The arm the cells are cut on: whether the weights are not all one
    /// plain constant.
    pub(super) rational: bool,
    /// Each nonempty span's knot index and its cell, ascending.
    pub(super) cells: Vec<(usize, SpeedCell<T>)>,
}

/// **A spline's speed bound over each of its knot spans, read out of its
/// table once** ([`NurbsCurve3::speeds_by_span`]), for a walk that asks a
/// bound of every piece it reads. Its spans are the curve's own, so they
/// ascend and tile the domain.
#[derive(Clone, Debug)]
pub struct SpeedsBySpan<T>(Arc<[((T, T), T)]>);

impl<T: SpanLocate> SpeedsBySpan<T> {
    /// **A bound on the speed at every parameter between `a` and `b`**, in
    /// either order: the greatest of the bounds over the knot spans that
    /// the run is not proved clear of. The bound over a knot span bounds
    /// the speed at each of its parameters, and the spans tile the domain,
    /// so every parameter of the run lies in one that is read, and a run
    /// across a knot reads the spans on both sides. "Proved clear" compares
    /// brackets, so an undecided order reads the span. `None` for a run
    /// proved clear of them all, and where the net states no bound.
    ///
    /// **Over a box the answer holds every member's.** A run whose end
    /// straddles a knot has members that meet the span past it and members
    /// that do not, whose bound is the less. So where the run may meet a span
    /// that it is not proved to, the answer reaches down to the greatest over
    /// the spans that every member meets, and its upper end is the bound. It
    /// does not hold a member whose run lies wholly off the domain, whose own
    /// answer is `None`. The curve's other bounds over a run (its acceleration,
    /// its curvature, its least speed) give the one bound alone over a box, so a
    /// one-sided test that an answer rests on is not asked of them.
    #[must_use]
    pub fn over(&self, (a, b): (T, T)) -> Option<T> {
        let run = (a.min(b), a.max(b));
        let met = spans_met(&self.0, |&(ends, _)| ends, run);
        let greatest = |bounds: &mut dyn Iterator<Item = T>| bounds.reduce(T::max);
        let most = greatest(&mut met.iter().map(|&(_, bound)| bound))?;
        let every = |ends: (T, T)| proved_past(run.1, ends.0) && proved_past(ends.1, run.0);
        if met.iter().all(|&(ends, _)| every(ends)) {
            return Some(most);
        }
        let sure = met.iter().filter(|&&(ends, _)| every(ends));
        // No span met by every member: each meets one of them.
        let least = greatest(&mut sure.map(|&(_, bound)| bound))
            .or_else(|| met.iter().map(|&(_, bound)| bound).reduce(T::min))?;
        Some(least.enclosure_hull(most))
    }

    /// How many knot spans the run between `a` and `b` is not proved clear
    /// of, which are the ones [`Self::over`] reads: none where the net
    /// states no bound.
    #[must_use]
    pub fn met(&self, (a, b): (T, T)) -> usize {
        spans_met(&self.0, |&(ends, _)| ends, (a.min(b), a.max(b))).len()
    }
}

/// Whether every value of `x` is proved past every value of `y`: where
/// neither this nor [`proved_below`] holds, a box has members either way.
/// An end that does not certify proves nothing.
fn proved_past<T: SpanLocate>(x: T, y: T) -> bool {
    match (x.structure_ends(), y.structure_ends()) {
        (Some(x), Some(y)) => x.lo() > y.hi(),
        _ => false,
    }
}

impl<T: SpanLocate> NurbsCurve3<T> {
    /// The curve's speed bounds by knot span
    /// ([`Self::span_speed_upper_bounds`]), none where the net states none.
    /// **Held with the curve**, as every meter of it is ([`session_memo`]): a
    /// walk asks for them once for each point it is run from.
    #[must_use]
    pub fn speeds_by_span(&self) -> SpeedsBySpan<T> {
        session_memo(&self.memo.speeds_by_span, || {
            SpeedsBySpan(self.span_speed_upper_bounds().unwrap_or_default().into())
        })
    }
}

/// **How many knot spans this thread has cut into their speed pieces**: a
/// reader that must not bound one span's speed twice, or a span it does
/// not reach, is pinned by the count and not by a clock. A pass over a
/// whole net counts each of its nonempty spans. Built for this crate's
/// tests and under `test-support`.
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod speed_cuts {
    use geom_core::spline::SpanLocate;
    use std::cell::{Cell, RefCell};
    use std::collections::HashSet;

    /// What a cut reads, value for value: whether its scalar proves, the
    /// arm, then each knot, weight and control coordinate of the span's
    /// window as its bracket's bits.
    type Window = (bool, bool, Vec<Option<[u64; 2]>>);

    /// The knot spans one run cut.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SpanCuts {
        /// How many.
        pub spans: u64,
        /// How many of them the run had cut before: a span with the same
        /// knots, weights and control points, on whatever curve.
        pub again: u64,
    }

    /// The knot spans one run cut into their speed pieces.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct SpeedCuts {
        /// At a scalar that proves ([`geom_core::Witness::Exact`]).
        pub certified: SpanCuts,
        /// At any other.
        pub read: SpanCuts,
    }

    thread_local! {
        static TAKEN: Cell<u64> = const { Cell::new(0) };
        static RUN: RefCell<Option<(SpeedCuts, HashSet<Window>)>> = const { RefCell::new(None) };
    }

    /// One span cut, which reads `values` on the arm `rational`.
    pub(in crate::curves::nurbs) fn cut<T: SpanLocate>(
        rational: bool,
        values: impl Iterator<Item = T>,
    ) {
        if geom_core::k_stats::held_check::running() {
            return;
        }
        TAKEN.with(|n| n.set(n.get() + 1));
        RUN.with_borrow_mut(|run| {
            if let Some((cuts, seen)) = run {
                let lane = match T::WITNESS {
                    geom_core::Witness::Exact => &mut cuts.certified,
                    geom_core::Witness::Inexact => &mut cuts.read,
                };
                let bits = |x: T| {
                    x.structure_ends()
                        .map(|e| [e.lo().to_bits(), e.hi().to_bits()])
                };
                let window = (
                    T::WITNESS == geom_core::Witness::Exact,
                    rational,
                    values.map(bits).collect(),
                );
                lane.spans += 1;
                lane.again += u64::from(!seen.insert(window));
            }
        });
    }

    /// The cuts `f` takes on this thread, and its answer. A run inside
    /// another counts for itself alone.
    #[cfg(feature = "test-support")]
    pub(crate) fn told_apart_by<R>(f: impl FnOnce() -> R) -> (SpeedCuts, R) {
        let outer = RUN.replace(Some(Default::default()));
        let out = f();
        let run = RUN.replace(outer);
        (run.map_or_else(SpeedCuts::default, |(cuts, _)| cuts), out)
    }

    /// How many cuts `f` takes on this thread, and its answer.
    #[cfg(test)]
    pub(in crate::curves) fn taken_by<R>(f: impl FnOnce() -> R) -> (u64, R) {
        let before = TAKEN.with(Cell::get);
        let out = f();
        (TAKEN.with(Cell::get) - before, out)
    }
}

impl<T: SpanLocate> NurbsCurve3<T> {
    /// **This curve, holding `whole`'s speeds on every span that is one of
    /// `whole`'s**: a span whose window of knots, control points and
    /// weights is `whole`'s, value for value ([`geom_core::Real::same_value`]), takes
    /// `whole`'s cell, so what either reads there the other is served, and
    /// it is the bits a cut of its own would give ([`SpeedCell`]). Every
    /// other span keeps a cell of its own, and a curve that has read a
    /// speed already keeps all of its own. For a curve cut from one that
    /// outlives it: the cut moves only the windows at its two ends.
    ///
    /// Nothing is owed: a span that is not `whole`'s is found so. A scalar
    /// whose values are never the same shares nothing, and there `whole`
    /// is not asked for: making it can cost, and at a symbolic scalar it
    /// mints nodes that no answer reads. So it is a closure.
    #[must_use]
    pub(crate) fn sharing_speeds(self, whole: impl FnOnce() -> Self) -> Self {
        if !T::zero().same_value(T::zero()) {
            return self;
        }
        let whole = whole();
        let theirs = whole.speed_spans();
        let rational = self.is_rational();
        if self.knots.degree() != whole.knots.degree() || rational != theirs.rational {
            return self;
        }
        let (held, whole_held) = (self.knots.values(), whole.knots.values());
        // The first of `whole`'s spans that ends past where span `i`
        // starts, which both walk to in order.
        let mut at = 0;
        let mut shared = |i: usize| -> Option<SpeedCell<T>> {
            while proved_below(whole_held[theirs.cells.get(at)?.0 + 1], held[i]) {
                at += 1;
            }
            let (j, cell) = &theirs.cells[at];
            self.same_window(i, &whole, *j)?.then(|| cell.clone())
        };
        self.memo.speed_spans.get_or_init(|| SpeedSpans {
            rational,
            cells: self
                .nonempty_spans()
                .map(|i| (i, shared(i).unwrap_or_default()))
                .collect(),
        });
        self
    }

    /// Whether span `i` of this curve reads what span `j` of `other`, of
    /// one degree with it, does, value for value ([`geom_core::Real::same_value`]).
    /// `None` past either net.
    fn same_window(&self, i: usize, other: &Self, j: usize) -> Option<bool> {
        let (ours, theirs) = (self.window_values(i)?, other.window_values(j)?);
        Some(ours.zip(theirs).all(|(x, y)| x.same_value(y)))
    }

    /// All that span `k`'s speeds are cut from but the arm: the `2p` knots
    /// of the derivative there, and the window of weights and control
    /// points.
    ///
    /// Every field that states the curve is named, as in
    /// [`NurbsCurve3::same_values`]: one added to the curve does not
    /// compile in either until it is read there or passed over.
    fn window_values(&self, k: usize) -> Option<impl Iterator<Item = T> + '_> {
        let Self {
            knots,
            control,
            weights,
            memo: _,
            spans: _,
        } = self;
        let p = knots.degree();
        let window = k.checked_sub(p)?..=k;
        let knots = knots.values().get(k + 1 - p..=k + p)?.iter();
        let weights = weights.values().get(window.clone())?.iter();
        let points = control.get(window)?.iter();
        Some((knots.chain(weights).copied()).chain(points.flat_map(|q| [q.x, q.y, q.z])))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::SPEED_PIECE_SPLITS;
    use super::{NurbsCurve3, speed_cuts};
    use geom_core::spline::{self, KnotVector, Knots, SpanLocate};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Dual, Interval, Point3, Real};

    /// A cubic of `spans` nonempty spans, uneven knots, its weights uneven
    /// where `rational`.
    fn long_net(spans: usize, rational: bool) -> NurbsCurve3<f64> {
        let mut knots = vec![0.0; 4];
        knots.extend((1..spans).map(|i| i as f64 + 0.3 * (i as f64).sin()));
        knots.extend([spans as f64; 4]);
        let points = (0..spans + 3)
            .map(|i| i as f64)
            .map(|s| Point3::new(s, 3.0 * (0.4 * s).sin(), (0.9 * s).cos()))
            .collect();
        let weights = (0..spans + 3)
            .map(|i| {
                if rational {
                    [1.0, 2.5, 0.4][i % 3]
                } else {
                    1.0
                }
            })
            .collect();
        NurbsCurve3::new(KnotVector::clamped(knots, 3).unwrap(), points, weights).unwrap()
    }

    /// [`NurbsCurve3::length_upper_bound`] summed over every piece of the
    /// net, each cut here.
    fn length_over_all_pieces<T: SpanLocate>(c: &NurbsCurve3<T>, lo: T, hi: T) -> T {
        let points: Vec<[T; 3]> = c.control().iter().map(|p| [p.x, p.y, p.z]).collect();
        let weights = c.is_rational().then_some(c.held_weights());
        let held = c.knot_values().values();
        spline::speed_pieces_by_span(c.knot_values(), &points, weights, SPEED_PIECE_SPLITS)
            .unwrap()
            .iter()
            .flat_map(|(i, pieces)| {
                let at = move |j: usize| T::station(held[*i], held[*i + 1], j, pieces.len());
                pieces.iter().enumerate().map(move |(j, piece)| {
                    let covered = hi.min(at(j + 1)) - lo.max(at(j));
                    piece.sup_norm() * covered.max(T::zero())
                })
            })
            .fold(T::zero(), |acc, x| acc + x)
    }

    /// **A curve and its clones hand out one list of speed bounds**, the one
    /// that its table gives. Red where the list is collected at each ask.
    #[test]
    fn a_curves_list_of_speeds_is_collected_once() {
        let c = long_net(12, true);
        let list = c.speeds_by_span();
        assert_eq!(list.0[..], c.span_speed_upper_bounds().unwrap());
        for of in [&c, &c.clone()] {
            assert!(std::sync::Arc::ptr_eq(&list.0, &of.speeds_by_span().0));
        }
    }

    /// **A span takes another curve's cell only where all it reads is the
    /// same**: against a rational cubic, a curve that moves one weight, one
    /// interior knot or one coordinate of one control point cuts for itself
    /// each span whose window holds the change, and shares every other; one
    /// on the other arm shares nothing. Red where the comparison leaves out
    /// the weights, the knots, a coordinate or the arm.
    #[test]
    fn a_span_shares_a_cell_only_where_all_it_reads_is_the_same() {
        let whole = long_net(12, true);
        let _ = whole.span_speed_upper_bounds();
        let (kv, p, w) = (
            whole.knot_values().clone(),
            whole.control().to_vec(),
            whole.weights().to_vec(),
        );
        let cuts = |kv: &Knots<f64>, p: &[Point3<f64>], w: &[f64]| {
            let of = NurbsCurve3::new(kv.clone(), p.to_vec(), w.to_vec()).unwrap();
            let of = of.sharing_speeds(|| whole.clone());
            let own = NurbsCurve3::new(kv.clone(), p.to_vec(), w.to_vec()).unwrap();
            let (cut, read) = speed_cuts::taken_by(|| of.span_speed_upper_bounds().unwrap());
            assert_eq!(
                read,
                own.span_speed_upper_bounds().unwrap(),
                "its own bounds"
            );
            cut
        };
        assert_eq!(cuts(&kv, &p, &w), 0, "the same curve");
        let mut other = w.clone();
        other[6] *= 1.5;
        assert_eq!(cuts(&kv, &p, &other), 4, "a weight moved");
        for c in 0..3 {
            let mut other = p.clone();
            let q = &mut other[6];
            *[&mut q.x, &mut q.y, &mut q.z][c] += 0.25;
            assert_eq!(cuts(&kv, &other, &w), 4, "coordinate {c} moved");
        }
        let mut knots = whole.knot_values().values().to_vec();
        knots[8] += 0.05;
        let moved = Knots::from(KnotVector::clamped(knots, 3).unwrap());
        assert_eq!(cuts(&moved, &p, &w), 6, "a knot moved");
        // On a net whose weights are one but for the first, the spans past
        // it read windows a polynomial net has too, on the other arm.
        let ones = vec![1.0; w.len()];
        let mut first = ones.clone();
        first[0] = 2.5;
        let nearly = NurbsCurve3::new(kv.clone(), p.clone(), first).unwrap();
        let _ = nearly.span_speed_upper_bounds();
        let plain = NurbsCurve3::new(kv, p, ones)
            .unwrap()
            .sharing_speeds(|| nearly.clone());
        let (cut, _) = speed_cuts::taken_by(|| plain.span_speed_upper_bounds());
        assert_eq!(cut, 12, "the other arm");
    }

    /// **A length bound's tangent at a knot is its rate into the stretch**:
    /// where an end that moves lies on a knot, the tangent is the
    /// difference quotient toward the stretch's inside, the speed bound
    /// there on the inner side alone. Red where the span past the end is
    /// charged too: its overlap is a tie at zero, whose tangent is the
    /// end's, so its speed would be added to the inner one's.
    #[test]
    fn a_length_bounds_tangent_at_a_knot_is_its_rate_into_the_stretch() {
        let c = long_net(12, true);
        let moving = c.fixture_at(Dual::constant);
        let knots: Vec<f64> = c.knot_values().breakpoints().collect();
        let h = 1e-6;
        for &at in &knots[2..10] {
            let (before, after) = (at - 0.7, at + 0.7);
            let tangent = |a, b| moving.length_upper_bound(a, b).deriv;
            let (held, moved) = (Dual::constant, Dual::new(at, 1.0));
            let stop =
                (c.length_upper_bound(before, at) - c.length_upper_bound(before, at - h)) / h;
            let start = (c.length_upper_bound(at + h, after) - c.length_upper_bound(at, after)) / h;
            for (end, read, inward) in [
                ("stop", tangent(held(before), moved), stop),
                ("start", tangent(moved, held(after)), start),
            ] {
                assert!(
                    (read - inward).abs() < 1e-6,
                    "the knot {at}, the {end}: tangent {read}, the difference {inward}"
                );
            }
        }
    }

    /// **A span the stretch is clear of leaves nothing on the bound**: on a
    /// net whose last speeds pass the scalar's range, so are unbounded
    /// above, a stretch across the first spans reads the bits, ends and
    /// decoration, that it reads on the net without that point. Red where
    /// a clear span is charged its zero, which carries the unbounded
    /// factor's decoration.
    #[test]
    fn a_clear_spans_unbounded_speed_leaves_nothing_on_a_length() {
        use geom_core::scalar_map::Included as _;
        let near = long_net(12, false);
        let mut points = near.control().to_vec();
        points[14].x = 1e200;
        let far = NurbsCurve3::new(near.knot_values().clone(), points, vec![1.0; 15]);
        let (near, far): (NurbsCurve3<Interval>, NurbsCurve3<Interval>) =
            (near.included(), far.unwrap().included());
        assert!(!far.speed_upper_bound().get().is_bounded(), "the fixture");
        let over = |c: &NurbsCurve3<Interval>| {
            c.length_upper_bound(Interval::from_f64(1.5), Interval::from_f64(3.5))
        };
        assert!(over(&far).same_value(over(&near)), "{:?}", over(&far));
        assert!(over(&far).is_bounded());
    }

    /// **An ask of a short stretch of a long net costs its own spans, once**:
    /// of 200 spans a stretch across three cuts three, whichever clone
    /// asks and however often, a stretch that shares one of them cuts the
    /// one that is new, the per-span bounds cut the rest, and the whole's
    /// upper and lower bounds then none. What each answers is what the
    /// pieces of the whole net give, bit for bit. On both arms, at `f64`
    /// and at `Interval`. Red where the table is not held, is filled
    /// whole, or an ask reads a span it is clear of.
    #[test]
    fn a_short_ask_of_a_long_net_cuts_its_own_spans_once() {
        fn at<T: SpanLocate>(c: &NurbsCurve3<T>, bits: impl Fn(T) -> (u64, u64)) {
            let early = c.clone();
            let v = |x: f64| T::from_f64(x);
            let ask = |of: &NurbsCurve3<T>, a: f64, b: f64| {
                let (cut, length) = speed_cuts::taken_by(|| of.length_upper_bound(v(a), v(b)));
                let whole = length_over_all_pieces(of, v(a.min(b)), v(a.max(b)));
                assert_eq!(bits(length), bits(whole), "the length over [{a}, {b}]");
                cut
            };
            let k = |i: usize| i as f64 + 0.3 * (i as f64).sin();
            let (a, b) = (k(57) + 0.2, k(59) + 0.1);
            assert_eq!(ask(c, a, b), 3, "the first ask");
            assert_eq!(ask(c, b, a), 0, "the same stretch run back");
            assert_eq!(ask(&early, a, b), 0, "a clone's ask");
            assert_eq!(ask(c, b, k(60) + 0.1), 1, "a stretch sharing a span");
            // Ending on a knot: the span past it is not reached.
            assert_eq!(ask(c, k(100), k(101)), 1, "one span, end to end");
            let (cut, spans) = speed_cuts::taken_by(|| c.span_speed_upper_bounds().unwrap());
            assert_eq!((cut, spans.len()), (195, 200), "every span's bound");
            let (cut, _) = speed_cuts::taken_by(|| early.speed_upper_bound());
            assert_eq!(cut, 0, "the whole's bound after every span's");
            let (cut, floor) = speed_cuts::taken_by(|| early.piece_floor(early.is_rational()));
            assert_eq!(cut, 0, "the floor after every span's");
            let pieces = c.speed_pieces(c.is_rational()).unwrap();
            let least = (pieces.iter().map(spline::QuotientPiece::inf_norm)).reduce(Real::min);
            assert_eq!(bits(floor), bits(least.unwrap()), "the floor");
        }
        for rational in [false, true] {
            let c = long_net(200, rational);
            at(&c, |x: f64| (x.to_bits(), 0));
            let boxed = geom_core::scalar_map::Included::included::<Interval>(&c);
            at(&boxed, |x: Interval| (x.lo().to_bits(), x.hi().to_bits()));
        }
    }
}
