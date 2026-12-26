//! **A piece of a walked span, as numbers beside the scalar.**
//!
//! A walk that cuts a span down at points it tries has to know how long a
//! piece is and when to stop. Read off the piece's own parameters at an
//! enclosure, neither holds: `l + (r − l)·k` widens at every cut, so after
//! a few dozen the ends' enclosures overlap and a cut leaves the piece as
//! it was. Where a piece is cut is a choice and no claim, so a piece is
//! held as two `f64` numbers ([`Shares`]), and what is true of the span
//! there is read at the scalar.
//!
//! **No cut without the floor.** The points a piece may be cut at come only
//! from [`Shares::cuts`], which asks whether the piece is over its walk's
//! floor first. The floor is the walk's own to state, in its own unit.

use crate::half_angle::SPLITS;
use geom_core::{Lit, Real};

/// A piece of a span: where it starts and stops, `from < to`, in whatever
/// number runs along the span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shares {
    pub(crate) from: f64,
    pub(crate) to: f64,
}

/// A place a piece may be cut: the share of the piece, and where that is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cut {
    pub(crate) share: Lit,
    pub(crate) at: f64,
}

impl Shares {
    /// A whole span, as shares of itself.
    pub(crate) const WHOLE: Self = Self { from: 0.0, to: 1.0 };

    /// How long the piece is.
    pub(crate) fn length(self) -> f64 {
        self.to - self.from
    }

    /// **The places the piece may be cut**, in the order they are tried
    /// ([`SPLITS`]), each strictly inside it: `None` where `over_the_floor`
    /// says that it is cut no finer.
    pub(crate) fn cuts(self, over_the_floor: bool) -> Option<impl Iterator<Item = Cut>> {
        over_the_floor.then(|| {
            SPLITS
                .into_iter()
                .map(move |share| Cut {
                    share,
                    at: self.from + self.length() * share.get(),
                })
                .filter(move |cut| self.from < cut.at && cut.at < self.to)
        })
    }

    /// Its two parts either side of `at`, in order.
    pub(crate) fn cut_at(self, at: f64) -> [Self; 2] {
        [Self { to: at, ..self }, Self { from: at, ..self }]
    }

    /// Where it is halved, `None` where no `f64` lies inside it.
    pub(crate) fn middle(self) -> Option<f64> {
        let m = geom::mid_param(self.from, self.to);
        (self.from < m && m < self.to).then_some(m)
    }

    /// Its two ends as parameters of the span `(t0, t1)` it is shares of.
    pub(crate) fn of<T: Real>(self, span: (T, T)) -> (T, T) {
        (param_at(self.from, span), param_at(self.to, span))
    }
}

/// The parameter of `(t0, t1)` at the share `at` of it: the step that takes
/// a place a walk chose to the scalar. An end of the span is the span's own.
pub(crate) fn param_at<T: Real>(at: f64, (t0, t1): (T, T)) -> T {
    if at <= 0.0 {
        t0
    } else if at >= 1.0 {
        t1
    } else {
        t0 + (t1 - t0) * T::from_place(at)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Shares, param_at};

    /// **A piece shortens at every cut**, toward either end of the span:
    /// at most `0.88` of it is left, down to a length of `1e-12`.
    #[test]
    fn a_piece_shortens_at_every_cut() {
        for to_the_end in [false, true] {
            let mut piece = Shares::WHOLE;
            while piece.length() > 1e-12 {
                let cut = piece.cuts(true).unwrap().next().unwrap();
                let next = piece.cut_at(cut.at)[usize::from(to_the_end)];
                assert!(next.length() <= 0.88 * piece.length(), "{piece:?}");
                piece = next;
            }
        }
    }

    /// No cut is handed out at the floor, and a span's own ends come back
    /// as they are.
    #[test]
    fn no_cut_at_the_floor() {
        assert!(Shares::WHOLE.cuts(false).is_none());
        assert_eq!(Shares::WHOLE.of((0.1, 0.7)), (0.1, 0.7));
        assert_eq!(param_at(0.5, (1.0, 3.0)), 2.0);
    }
}
