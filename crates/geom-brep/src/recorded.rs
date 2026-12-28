//! **A residual a certifying check decided zero, held with how it was
//! decided** ([`Recorded`]): the value the check read and the kind of
//! decision that let it pass ([`DecidedBy`]). A later read that needs
//! more than one such residual at one point composes them by kind
//! ([`Recorded::count`]) and decides the sum once, at its own level, so
//! no decision is taken twice and none is taken here.
//!
//! A residual is held only where the scalar certifies (the `geom-core`
//! README, DL5.3: no dual reaches a certificate): a record is built from
//! a [`geom_core::Certifies`] scalar's decision ([`Recorded::of`]), is
//! read onto another scalar only if that one certifies too
//! ([`Recorded::crossed`]), and travels in [`geom_core::Real::Carries`],
//! which a dual holds as [`geom_core::Uncertified`]. The derive path,
//! generic over every deciding scalar, holds none.

use geom_core::k_stats::ProofSought;
use geom_core::{Band, Certifies, Real, Sign, Witness};

/// **How a residual's zero was decided**, which is what a composed read
/// may count it as ([`Recorded::count`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecidedBy {
    /// The symbolic tier proved the residual identically zero
    /// ([`geom_core::MarginDiag::marked_proven`]): it counts nothing.
    Identity,
    /// An enclosure scalar read it ([`Witness::Exact`]): the value is an
    /// enclosure of the exact residual at every member, and counts as
    /// itself.
    Value,
    /// A point scalar passed it within the band ([`Witness::Inexact`]):
    /// its value is a rounded reading with no enclosure, and it counts
    /// the band. What the pass shows is the residual within the band plus
    /// whatever rounding the check discounted before it decided: check 5
    /// decides its distance less that rounding (`charged_distance` in
    /// `pcurve_cache`), so its pass bounds the residual by `band.zero`
    /// and that discount, not by `band.zero` alone. This is the same
    /// concession a one-fact read of a corner makes, which takes check
    /// 5's verdict as it stands. An end pin is decided with no discount,
    /// so its pass is within `band.zero`.
    Band,
}

/// **A residual a certifying check decided zero**, with how
/// ([module docs](self)): built only from a [`Certifies`] scalar's
/// decision of zero.
#[derive(Clone, Copy, Debug)]
pub struct Recorded<T> {
    value: T,
    by: DecidedBy,
}

impl<T: Certifies> Recorded<T> {
    /// `value`, decided zero by `sought`: [`DecidedBy::Identity`] where
    /// the symbolic tier proved it, else by the scalar's witness kind. A
    /// record counts for less where its zero is proved, so it takes a decision
    /// that sought the proof ([`ProofSought`]).
    ///
    /// A decision other than zero is no residual's pass, and handing one
    /// in is a caller's bug: it is refused here, by name, rather than
    /// recorded as a pass.
    #[must_use]
    pub fn of(value: T, sought: ProofSought) -> Self {
        let decided = sought.decided();
        if decided.sign != Sign::Zero {
            unreachable!(
                "Recorded::of: a record holds a residual decided zero, and this one was decided \
                 {:?}",
                decided.sign
            );
        }
        let by = if sought.proven() {
            DecidedBy::Identity
        } else {
            match T::WITNESS {
                Witness::Exact => DecidedBy::Value,
                Witness::Inexact => DecidedBy::Band,
            }
        };
        Self { value, by }
    }
}

impl<T: Real> Recorded<T> {
    /// **A record stated outright**, for a fixture that holds a residual
    /// no check decided: test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn stated(value: T, by: DecidedBy) -> Self {
        Self { value, by }
    }

    /// How the residual was decided.
    #[must_use]
    pub fn by(&self) -> DecidedBy {
        self.by
    }

    /// **What the residual counts in a composed read** at `band`: nothing
    /// for an identity, the value's magnitude for a value read, the band
    /// for a pass at the band. A sum of these decided within the band at
    /// the read's level is one decision; two passes at the band sum past
    /// it, so a sum holding two never decides. A pass counts `band.zero`
    /// alone: for check 5's pass that leaves out the rounding it
    /// discounted before deciding, the concession [`DecidedBy::Band`]
    /// names; an end pin's pass has no discount to leave out.
    #[must_use]
    pub fn count(&self, band: Band) -> T {
        match self.by {
            DecidedBy::Identity => T::zero(),
            DecidedBy::Value => self.value.abs(),
            DecidedBy::Band => band.zero_width().at::<T>(),
        }
    }

    /// What the residual was read as: zero for an identity, the value's
    /// magnitude for a value read, and `None` for a pass at the band, which
    /// read no enclosure.
    #[must_use]
    pub fn read(&self) -> Option<T> {
        match self.by {
            DecidedBy::Identity => Some(T::zero()),
            DecidedBy::Value => Some(self.value.abs()),
            DecidedBy::Band => None,
        }
    }

    /// The record at another certifying scalar, its value read through
    /// `f` and its kind kept: the crossing a reader at another lane makes.
    #[must_use]
    pub fn crossed<U: Certifies>(&self, f: impl FnOnce(T) -> U) -> Recorded<U> {
        Recorded {
            value: f(self.value),
            by: self.by,
        }
    }
}
