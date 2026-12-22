//! A face's **orientation sense**: whether its outward normal is its
//! surface's chart normal or the chart normal's negation (DESIGN, "face
//! orientation sense"; STEP's `advanced_face.same_sense`).
//!
//! It is a type, not a `bool`, so that the one fold of the sense into a
//! direction is spelled through a door that names it:
//! [`OutwardNormal::from_chart`](crate::OutwardNormal::from_chart) for a
//! normal, and [`FaceSense::signed`] for a genuinely signed scalar (a
//! winding, a flux, a curvature measured along the outward normal). A
//! hand fold `if sense { v } else { -v }` does not compile.
//!
//! [`FaceSense::same_sense`] reads the bit for a reader that exchanges or
//! stores it (a STEP writer, a binding, a content hash) and for a
//! selection that is not a negation; it is not a fold.

use core::ops::{Neg, Not};

/// A face's orientation sense (module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FaceSense(bool);

impl FaceSense {
    /// The outward normal is the chart normal (STEP `same_sense = .T.`).
    pub const ALONG: Self = Self(true);
    /// The outward normal is the chart normal negated (STEP
    /// `same_sense = .F.`).
    pub const AGAINST: Self = Self(false);

    /// The sense a STEP `same_sense` flag, or a stored bit, states.
    #[must_use]
    pub const fn of_same_sense(same_sense: bool) -> Self {
        Self(same_sense)
    }

    /// The STEP `same_sense` flag: `true` exactly at [`FaceSense::ALONG`].
    /// For a reader that exchanges or stores the sense, or selects by it
    /// without negating anything; a value folded under the sense goes
    /// through [`FaceSense::signed`] or `OutwardNormal::from_chart`.
    #[must_use]
    pub const fn same_sense(self) -> bool {
        self.0
    }

    /// **The signed read**: `along` where the outward normal is the
    /// chart's, its negation where it is reversed. For a genuinely
    /// signed scalar measured along the chart normal; a normal itself is
    /// minted by `OutwardNormal::from_chart`.
    #[must_use]
    pub fn signed<T: Neg<Output = T>>(self, along: T) -> T {
        if self.0 { along } else { -along }
    }

    /// The opposite sense.
    #[must_use]
    pub const fn reversed(self) -> Self {
        Self(!self.0)
    }
}

impl Not for FaceSense {
    type Output = Self;

    fn not(self) -> Self {
        self.reversed()
    }
}
