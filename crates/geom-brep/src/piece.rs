//! **A function read over a piece of its parameter**, from its jet at
//! the piece's middle: the one home of the Taylor bound the root walks
//! read ([`Taylor`]), and of the bisection that closes on one sign change
//! inside a piece ([`sign_change`]).

use geom_core::{Decide, Indeterminate, Margin, Real, Rounded, Sign, SizedPass};

geom_core::decisions! {
    /// What a bisection reads of its own bracket.
    pub enum PieceRead {
        /// The bracket's middle lies between its ends.
        SignChangeOrder,
        /// An end stands close enough to the stretch that proves no side.
        SignChangeNear,
    }
}

/// The most halvings a bisection takes: past the 1100 or so an `f64`
/// bracket of normal parameters needs to close on adjacent scalars from
/// any finite width. Each loop stops first, where its middle is no
/// longer strictly between its ends.
// work-bound: unspendable — the ends are adjacent floats first
pub(crate) const HALVINGS: u32 = 1100;

/// **How near a bracket's ends are brought to a stretch where no side is
/// proved** ([`sign_change`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ends {
    /// As far as the scalar states a place: for a side that a band decides,
    /// where the stretch is the band's and its edge is a place the reader wants.
    Closed,
    /// To [`NEAR`] of the way: for a side that is a proof's, where the stretch is
    /// the enclosure's own width. No halving narrows that, so an end brought
    /// nearer says next to nothing more, and each halving is a reading that
    /// decides nothing. A scalar whose every sign is decided has no such stretch.
    Near,
}

/// The share of an end's way to the undecided middle that [`Ends::Near`] leaves:
/// the end then stands off the stretch by at most a sixty-third of the stretch's
/// part on the end's side.
const NEAR: f64 = 1.0 / 64.0;

/// Why an end not shown near enough is brought nearer. The bracket holds the change either
/// way. What is read from it at a place of its own is drawn for, a box against its
/// members, in `profile`'s `boxed_joint_fuzz`.
const STOPPED: &str = "an end is a parameter proved on its own side wherever it stops, so the \
                       bracket holds every member's change; a member whose every sign is \
                       decided comes to no such stretch";

/// **What a bisection reads at a parameter** ([`sign_change`]): the side
/// of the change it is proved on, a proved zero, or no side proved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The bracket's start's side.
    Start,
    /// The other side.
    End,
    /// Zero: the change itself.
    Zero,
    /// Neither side proved (an enclosure that straddles zero).
    Unproved,
}

impl Side {
    /// A proved sign's side, `start` being the sign at the bracket's
    /// start.
    pub(crate) fn of(read: Result<Sign, Indeterminate>, start: Sign) -> Self {
        match read {
            Ok(Sign::Zero) => Self::Zero,
            Ok(sign) if sign == start => Self::Start,
            Ok(_) => Self::End,
            Err(_) => Self::Unproved,
        }
    }
}

/// **The bracket about one sign change on `(l, r)`**, `side` reading the
/// side each parameter is proved on. Halved while the middle is strictly
/// between the ends by exact order (`f64`: until they are adjacent), the
/// part that holds the change kept; a middle proved zero is read as the
/// far side, so the bracket's second end may be the zero itself.
/// Where a middle's side is not proved (an enclosure scalar's straddle),
/// each end is then moved towards it alone, to a parameter proved
/// on its own side, as near as `ends` says: the two ends are each a parameter
/// read on one side, never a hull, and every member's change lies between them.
pub(crate) fn sign_change<T: Decide>(
    side: &impl Fn(T) -> Side,
    (l, r): (T, T),
    ends: Ends,
) -> (T, T) {
    let between = |a: T, b: T| {
        let c = geom_core::mid_param(a, b);
        let ahead = |x: T, y: T| {
            matches!(
                geom_core::k_stats::param_order(PieceRead::SignChangeOrder, y, x),
                Ok(Sign::Positive)
            )
        };
        (ahead(a, c) && ahead(c, b)).then_some(c)
    };
    let (mut lo, mut hi) = (l, r);
    let mut gap = None;
    for _ in 0..HALVINGS {
        let Some(c) = between(lo, hi) else {
            break;
        };
        match side(c) {
            Side::Start => lo = c,
            Side::End | Side::Zero => hi = c,
            Side::Unproved => {
                gap = Some(c);
                break;
            }
        }
    }
    let Some(gap) = gap else {
        return (lo, hi);
    };
    // `end` proved on its side and `open` not, on the way from `end` to `gap`.
    let near = |end: T, open: T| {
        ends == Ends::Near
            && !crate::half_angle::x3::CLOSED.load(core::sync::atomic::Ordering::Relaxed)
            && geom_core::k_stats::prove_one_sided(
                PieceRead::SignChangeNear,
                Margin::of(
                    (gap - end).abs()
                        * T::from_f64(crate::half_angle::x3::share(
                            if crate::half_angle::x3::mutant(11) {
                                0.5
                            } else {
                                NEAR
                            },
                        ))
                        - (open - end).abs(),
                ),
                STOPPED,
            )
            .prunes(SizedPass::NonNegative)
            .is_some()
    };
    let (mut a, mut b) = (lo, gap);
    for _ in 0..HALVINGS {
        if near(a, b) {
            if crate::half_angle::x3::mutant(9) {
                a = b;
            }
            break;
        }
        let Some(c) = between(a, b) else { break };
        if side(c) == Side::Start { a = c } else { b = c }
    }
    let (mut c, mut d) = (gap, hi);
    for _ in 0..HALVINGS {
        if !crate::half_angle::x3::mutant(10) && near(d, c) {
            break;
        }
        let Some(m) = between(c, d) else { break };
        if matches!(side(m), Side::End | Side::Zero) {
            d = m
        } else {
            c = m
        }
    }
    (a, d)
}

/// **Bounds on `f`, `f′` and `f″` over the piece of half-width `w`**
/// about a middle where `f` and its first `N − 1` derivatives read
/// `jet`, each within its bound, and `|f⁽ᴺ⁾|` is at most `top`
/// throughout: Taylor's theorem about the middle, every term read
/// through its magnitude, so each bound holds for the exact `f`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Taylor<T> {
    /// A lower bound on `|f|` over the piece (negative where the bound
    /// reaches zero).
    pub(crate) least: T,
    /// An upper bound on `|f|` over the piece.
    pub(crate) most: T,
    /// A lower bound on `|f′|` over the piece (negative where the bound
    /// reaches zero).
    pub(crate) least_slope: T,
    /// An upper bound on `|f′|` over the piece.
    pub(crate) most_slope: T,
    /// An upper bound on `|f″|` over the piece.
    pub(crate) most_bend: T,
    /// An upper bound on how far `f″` moves from its middle's value over
    /// the piece.
    pub(crate) bend_drift: T,
}

/// `c·wᵏ/k!`, the `k`-th Taylor term of a coefficient bound `c`, for
/// `k` up to five (the longest jet [`Taylor::over`] takes, and its
/// remainder).
fn term<T: Real>(c: T, w: T, k: usize) -> T {
    let factorial = match k {
        0 => return c,
        1 => return c * w,
        2 => T::from_f64(2.0),
        3 => T::from_f64(6.0),
        4 => T::from_f64(24.0),
        5 => T::from_f64(120.0),
        _ => unreachable!("a Taylor term of order {k}, past the five a jet holds"),
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    let power = w.powi(k as i32);
    c * power / factorial
}

impl<T: Real> Taylor<T> {
    /// [`Taylor`] of the jet `jet` (`N` from 3 to 5 terms) and the bound
    /// `top` on the next derivative, over half-width `w`.
    pub(crate) fn over<const N: usize>(jet: [Rounded<T>; N], top: T, w: T) -> Self {
        Self::of::<N>(
            core::array::from_fn(|k| jet[k].magnitude()),
            [jet[0].room(), jet[1].room()],
            top,
            w,
        )
    }

    /// [`Taylor`] of the jet's values as read, `jet`, claiming nothing
    /// about their rounding: each term's magnitude is its value's, and
    /// the least `|f|` and `|f′|` start from those values. A search at
    /// `f64` proves which root a number stands for, not how near it lies
    /// (`crates/geom-core/README.md` DL5.2).
    pub(crate) fn of_values<const N: usize>(jet: [T; N], top: T, w: T) -> Self {
        let magnitude: [T; N] = core::array::from_fn(|k| jet[k].abs());
        Self::of(magnitude, [magnitude[0], magnitude[1]], top, w)
    }

    /// [`Taylor`] of each term's bound on its magnitude, `magnitude`, and
    /// the least the first two can be, `room`.
    fn of<const N: usize>(magnitude: [T; N], room: [T; 2], top: T, w: T) -> Self {
        const { assert!(N >= 3 && N <= 5, "a jet of three to five terms") };
        // The bound on `|f⁽ʲ⁾|` over the piece: its terms from `j` on.
        let swing = |j: usize, from: usize| {
            let tail = (from..N).fold(None, |sum: Option<T>, k| {
                let t = term(magnitude[k], w, k - j);
                Some(sum.map_or(t, |s| s + t))
            });
            let last = term(top, w, N - j);
            tail.map_or(last, |s| s + last)
        };
        let fall = swing(0, 1);
        let turn = swing(1, 2);
        let drift = swing(2, 3);
        Self {
            least: room[0] - fall,
            most: magnitude[0] + fall,
            least_slope: room[1] - turn,
            most_slope: magnitude[1] + turn,
            most_bend: magnitude[2] + drift,
            bend_drift: drift,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **Each bound holds the exact function over the piece, and each
    /// charges the jet's bounds.** `f = sin` about `m = 0.4`, `w = 0.3`,
    /// its jet read exactly but for a bound of `10⁻³` on each term, `top
    /// = 1`: sampled densely, `|f|`, `|f′|` and `|f″|` stay inside the
    /// bounds, and each bound is within its terms' sum of the samples'
    /// extremes. Read on the values alone, each bound moves by its
    /// bound's share: the least ones by `10⁻³` and `10⁻³·(1 + w)`, the
    /// most ones likewise.
    #[test]
    fn the_bounds_hold_the_function_and_charge_the_jet() {
        let (m, w, e) = (0.4_f64, 0.3_f64, 1e-3);
        let (s, c) = m.sin_cos();
        let jet = [s, c, -s, -c].map(|value| Rounded { value, error: e });
        let b = Taylor::over(jet, 1.0, w);
        let mut extremes = [f64::INFINITY, 0.0, f64::INFINITY, 0.0, 0.0];
        for i in 0..=1000 {
            let t = m - w + 2.0 * w * f64::from(i) / 1000.0;
            let (fs, fc) = t.sin_cos();
            extremes[0] = extremes[0].min(fs.abs());
            extremes[1] = extremes[1].max(fs.abs());
            extremes[2] = extremes[2].min(fc.abs());
            extremes[3] = extremes[3].max(fc.abs());
            extremes[4] = extremes[4].max(fs.abs());
        }
        let [f_lo, f_hi, d_lo, d_hi, bend_hi] = extremes;
        assert!(
            b.least <= f_lo && f_lo - b.least < 0.2,
            "least {b:?} against {f_lo}"
        );
        assert!(
            b.most >= f_hi && b.most - f_hi < 0.2,
            "most {b:?} against {f_hi}"
        );
        assert!(
            b.least_slope <= d_lo && d_lo - b.least_slope < 0.2,
            "least slope {b:?}"
        );
        assert!(
            b.most_slope >= d_hi && b.most_slope - d_hi < 0.2,
            "most slope {b:?}"
        );
        assert!(
            b.most_bend >= bend_hi && b.most_bend - bend_hi < 0.2,
            "most bend {b:?}"
        );
        let bare = Taylor::over(jet.map(|r| Rounded::exact(r.value)), 1.0, w);
        let fall = e * (w + w.powi(2) / 2.0 + w.powi(3) / 6.0);
        let turn = e * (w + w.powi(2) / 2.0);
        let close = |a: f64, b: f64, what: &str| {
            assert!((a - b).abs() < 1e-12, "{what}: {a} against {b}");
        };
        close(
            bare.least - b.least,
            e + fall,
            "the least value charges f's and the fall's bounds",
        );
        close(
            b.most - bare.most,
            e + fall,
            "the most value charges them too",
        );
        close(
            bare.least_slope - b.least_slope,
            e + turn,
            "the least slope charges f′'s and the turn's",
        );
        close(
            b.most_slope - bare.most_slope,
            e + turn,
            "the most slope too",
        );
        close(
            b.most_bend - bare.most_bend,
            e * (1.0 + w),
            "the most bend charges f″'s and f‴'s",
        );
        close(
            b.bend_drift - bare.bend_drift,
            e * w,
            "the bend's drift charges f‴'s",
        );
    }

    /// **The sign change is closed to adjacent scalars, wherever it
    /// stands.** `g = t − c` on `(0, 1)`, `c` from `0.3` down to
    /// `10⁻³⁰⁰`: the bracket holds `c` and its ends are adjacent `f64`s,
    /// past the 64 halvings a fixed count would stop at.
    #[test]
    fn the_sign_change_closes_to_adjacent_scalars() {
        for c in [0.3, 1e-5, 1e-30, 1e-300] {
            let side = |t: f64| {
                let sign = if t < c {
                    Sign::Negative
                } else if t > c {
                    Sign::Positive
                } else {
                    Sign::Zero
                };
                super::Side::of(Ok(sign), Sign::Negative)
            };
            let (lo, hi) = sign_change(&side, (0.0, 1.0), Ends::Closed);
            assert!(lo <= c && c <= hi, "({lo:e}, {hi:e}) holds {c:e}");
            assert!(hi == lo.next_up(), "({lo:e}, {hi:e}) is closed");
        }
    }

    /// **An end is brought near the stretch that proves no side, in a handful
    /// of readings.** `g = t − c` on `(0, 1)`, `c` known to `±h` about a place
    /// off every dyadic share: the two ends hold the stretch, each stands off it
    /// by at most a sixty-third of its width, and the readings are counted at two
    /// widths a million apart, where closing each end on neighbouring scalars
    /// takes some fifty a side at either.
    #[test]
    fn an_end_is_brought_near_an_undecided_stretch_and_no_nearer() {
        for h in [1e-3, 1e-9] {
            let c = 0.317;
            let asked = core::cell::Cell::new(0);
            let side = |t: f64| {
                asked.set(asked.get() + 1);
                if t < c - h {
                    super::Side::Start
                } else if t > c + h {
                    super::Side::End
                } else {
                    super::Side::Unproved
                }
            };
            let (lo, hi) = sign_change(&side, (0.0, 1.0), Ends::Near);
            assert!(
                lo < c - h && c + h < hi,
                "({lo:e}, {hi:e}) holds {c} ± {h:e}"
            );
            let off = (c - h - lo).max(hi - c - h);
            assert!(
                off <= 2.0 * h / 63.0,
                "off the stretch by {off:e} at ±{h:e}"
            );
            let to_the_stretch = (1.0 / h).log2().ceil();
            assert!(
                f64::from(asked.get()) <= to_the_stretch + 20.0,
                "{} readings at ±{h:e}",
                asked.get()
            );
        }
    }
}
