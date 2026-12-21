//! **A residual a certifying check decided zero, held with how it was
//! decided** ([`Recorded`]): the value the check read and the kind of
//! decision that let it pass ([`DecidedBy`]). A later read that needs
//! more than one such residual at one point composes them by kind
//! ([`Recorded::charge`]) and decides the sum once, at its own level, so
//! no decision is taken twice and none is taken here.
//!
//! A residual is held only where the scalar certifies (the `geom-core`
//! README, DL5.3: no dual reaches a certificate): a record is built from
//! a [`geom_core::Certifies`] scalar's decision ([`Recorded::of`]) and
//! travels in [`geom_core::Real::Carries`], which a dual holds as
//! [`geom_core::Uncertified`]. The derive path, generic over every
//! deciding scalar, holds none.

use geom_core::{Band, Certifies, Decided, Real, Witness};

/// **How a residual's zero was decided**, which is what a composed read
/// may count it as ([`Recorded::charge`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecidedBy {
    /// The symbolic tier proved the residual identically zero
    /// ([`geom_core::MarginDiag::proven`]): it counts nothing.
    Identity,
    /// An enclosure scalar read it ([`Witness::Exact`]): the value is an
    /// enclosure of the exact residual at every member, and counts as
    /// itself.
    Value,
    /// A point scalar passed it within the band ([`Witness::Inexact`]):
    /// its value is a rounded reading with no enclosure, so all it shows
    /// is that the residual is within the band, and it counts the band.
    Band,
}

/// **A residual a certifying check decided zero**, with how
/// ([module docs](self)): built only from a [`Certifies`] scalar's
/// decision.
#[derive(Clone, Copy, Debug)]
pub struct Recorded<T> {
    value: T,
    by: DecidedBy,
}

impl<T: Certifies> Recorded<T> {
    /// `value`, decided zero by `decided`: [`DecidedBy::Identity`] where
    /// the symbolic tier proved it, else by the scalar's witness kind.
    #[must_use]
    pub fn of(value: T, decided: &Decided) -> Self {
        let by = if decided.margin.proven() || review_mutant("identity_any") {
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
    /// it, so a sum holding two never decides.
    #[must_use]
    pub fn charge(&self, band: Band) -> T {
        match self.by {
            DecidedBy::Identity if review_mutant("identity_value") => self.value.abs(),
            DecidedBy::Identity => T::zero(),
            DecidedBy::Value => self.value.abs(),
            DecidedBy::Band if review_mutant("band0") => T::zero(),
            DecidedBy::Band if review_mutant("band_esc") => band.escalate_width().at::<T>(),
            DecidedBy::Band => band.zero_width().at::<T>(),
        }
    }

    /// The record at another scalar, its value read through `f` and its
    /// kind kept: the crossing a reader at another lane makes.
    #[must_use]
    pub fn crossed<U>(&self, f: impl FnOnce(T) -> U) -> Recorded<U> {
        Recorded {
            value: f(self.value),
            by: self.by,
        }
    }
}

/// REVIEW PROBE: a mutant switch read from `REVIEW_MUTANT`.
#[doc(hidden)]
pub fn review_mutant(name: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("REVIEW_MUTANT").unwrap_or_default())
        .split(',')
        .any(|m| m == name)
}
