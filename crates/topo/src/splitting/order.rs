//! The order of one face's crossings along its section.
//!
//! Crossings of one face are either a real distance apart along its
//! section or one point computed twice, so they are compared on the run's
//! band. Crossings of different faces are never compared: a split asks
//! no order of them.

use crate::splitting::join::SplitJoinRead;
use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Margin, Sign};

use crate::validate::decide;
use geom_brep::order::insertion_sort_by;

geom_core::decisions! {
    /// How a split orders a face's crossings along its section.
    pub enum SplitOrderRead {
        /// Which of two points comes first along a line.
        LineOrder,
    }
}

/// One planar face's crossings ordered along its section line, from
/// their along-line coordinates `keys` (metres, in the face's
/// insertion order): [`sort_along`] with the gap `keys[a] − keys[b]`.
///
/// # Errors
///
/// [`sort_along`]'s.
pub(super) fn sort_along_line<T: Decide>(
    keys: &[T],
    band: Band,
) -> Result<Vec<usize>, Indeterminate> {
    sort_along(keys.len(), |a, b| keys[a] - keys[b], band)
}

/// One face's `n` crossings ordered along its section, from `gap(a, b)`:
/// how far crossing `a` lies past crossing `b` along the section, in
/// metres (insertion order is index order). Returns the permutation.
///
/// Every comparison is against the run's band (**`SplitOrderRead::LineOrder`**),
/// not the exact one: two crossings of one face are either a real
/// distance apart along its section or one point computed twice
/// (several null edges at one point — the Fig. 14.2 notch's tip — or a
/// crossing and its interval twin), and the exact band would order the
/// second kind by rounding or, on the interval lane, escalate on it. An
/// insertion sort that stops at the first predecessor not definitely
/// after leaves coincident crossings in insertion order; then
/// [`coincident_runs`] puts every run of Zero gaps back in insertion
/// order, so the result is a function of the verdicts.
///
/// **Residual: a chain of sub-ε gaps.** The comparator is banded, so
/// it is not transitive: three crossings of one face whose successive
/// gaps are each Zero (≤ ε) while their span lands in the window
/// `(ε, K·ε)` — all three within about `1.2·ε` of each other, a
/// cluster the reduction's own sliver gates normally refuse first —
/// sort in an order that can depend on their insertion order. The
/// result is still a function of the verdicts (the run is put back in
/// insertion order), but not of the positions alone.
///
/// # Errors
///
/// A comparison in the band's ambiguity window — two crossings of one
/// face neither certainly apart nor certainly at one point, whose
/// pairing the order decides.
pub(super) fn sort_along<T: Decide>(
    n: usize,
    gap: impl Fn(usize, usize) -> T,
    band: Band,
) -> Result<Vec<usize>, Indeterminate> {
    sort_along_runs(n, gap, band).map(|runs| runs.concat())
}

/// [`sort_along`], its crossings left in their runs at one point.
///
/// # Errors
///
/// [`sort_along`]'s.
pub(super) fn sort_along_runs<T: Decide>(
    n: usize,
    gap: impl Fn(usize, usize) -> T,
    band: Band,
) -> Result<Vec<Vec<usize>>, Indeterminate> {
    let mut sorted: Vec<usize> = (0..n).collect();
    insertion_sort_by(&mut sorted, |&before, &at| {
        Ok(
            decide(SplitOrderRead::LineOrder, Margin::of(gap(at, before)), band)
                .map_err(Escalation::erased)?
                == Sign::Negative,
        )
    })?;
    coincident_runs(sorted, gap, band)
}

/// `sorted` cut into its runs of successive crossings one point apart
/// (**`SplitJoinRead::LineGap`** Zero on `gap(next, previous)`), each in
/// insertion (index) order.
///
/// # Errors
///
/// A gap in the band's ambiguity window.
pub(super) fn coincident_runs<T: Decide>(
    sorted: Vec<usize>,
    gap: impl Fn(usize, usize) -> T,
    band: Band,
) -> Result<Vec<Vec<usize>>, Indeterminate> {
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for i in sorted {
        match runs.last_mut() {
            Some(run)
                if decide(
                    SplitJoinRead::LineGap,
                    Margin::of(gap(i, run[run.len() - 1])),
                    band,
                )
                .map_err(Escalation::erased)?
                    == Sign::Zero =>
            {
                run.push(i);
            }
            _ => runs.push(vec![i]),
        }
    }
    for run in &mut runs {
        run.sort_unstable();
    }
    Ok(runs)
}

/// [`sort_along_runs`] on a closed section, where `round(first, last)` is
/// the gap from crossing `last` on past where the parameter starts to
/// crossing `first`: the last run and the first are one where that is
/// nothing (**`SplitJoinRead::LineGap`** Zero).
///
/// # Errors
///
/// [`sort_along`]'s.
pub(super) fn sort_round_runs<T: Decide>(
    n: usize,
    gap: impl Fn(usize, usize) -> T,
    round: impl Fn(usize, usize) -> T,
    band: Band,
) -> Result<Vec<Vec<usize>>, Indeterminate> {
    let mut runs = sort_along_runs(n, &gap, band)?;
    if let [first, .., last] = &runs[..] {
        let round = Margin::of(round(first[0], last[0]));
        let sign = decide(SplitJoinRead::LineGap, round, band).map_err(Escalation::erased)?;
        if sign == Sign::Zero {
            let last = runs.pop().unwrap_or_default();
            runs[0].extend(last);
            runs[0].sort_unstable();
        }
    }
    Ok(runs)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// Along one line: ascending keys; keys a few ULPs apart (one point,
    /// computed twice) keep insertion order; a gap in the window
    /// refuses, naming the line-gap predicate.
    #[test]
    fn along_a_line_coincident_keys_keep_insertion_order_and_a_window_gap_refuses() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let up = |x: f64| f64::from_bits(x.to_bits() + 1);
        let keys = [2.0, up(up(0.5)), -1.0, 0.5, up(0.5)];
        assert_eq!(
            sort_along_line(&keys, band).unwrap(),
            vec![2, 1, 3, 4, 0],
            "−1, then the three keys at 0.5 in insertion order, then 2"
        );
        let mid = 0.5 * (1.0 + tol.k()) * tol.eps();
        let err = sort_along_line(&[0.0, mid], band).unwrap_err();
        assert_eq!(err.predicate, Some(SplitOrderRead::LineOrder.erased()));
    }
}
