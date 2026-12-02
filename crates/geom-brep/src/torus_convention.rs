//! **The ring-torus convention `R > r > 0` as a decision** (D3, D4 ¶1
//! (i)/(iv)): its two halves' subjects, levers and decided facts, in
//! the lowest crate that can name a [`SizedDecision`], so every door
//! that refuses a torus outside the convention reads one table: the
//! ring's mint in `geom` ([`geom::RingTorus`]) names its rows, tier 3
//! carries a decided half as a [`TorusRefusal`], and the Boolean's
//! escalation table names each half's subject.

use crate::recourse::{Refused, RefusedArm, RefusedSide, SizedDecision, SizedPass};

/// **A half of the ring-torus convention `R > r > 0`**, as a decision.
/// A torus outside it (no tube, a horn, a spindle) has no
/// representation, so every arm that refuses one refuses the torus's
/// own shape and ends in the half's one lever, whether its margin fell
/// in band or was decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "test-support", derive(strum::EnumIter))]
pub enum TorusConvention {
    /// Whether the tube radius is positive at the band
    /// (`torus_tube_positive`).
    ///
    /// Tier 3 reads the same datum under another question: whether it
    /// lies inside `Surface::Torus`'s range at all, an unbanded
    /// representability read ending in "give the tube radius a value
    /// inside its range" (`topo`'s `UnrepresentableSurfaceDatum`). A tube
    /// thinner than the band passes that read and refuses this one, so
    /// the two are different decisions with different levers, not two
    /// stories of one.
    Tube,
    /// Whether the tube radius is smaller than the ring radius
    /// (`ring_torus_convention`), the half tier 3 decides on the same
    /// band.
    Ring,
}

impl TorusConvention {
    /// What the half decides, as a clause with no colon or dash of its
    /// own.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Tube => "whether a torus's tube radius is positive",
            Self::Ring => "whether a torus's tube radius is smaller than its ring radius",
        }
    }

    /// The half's lever and the size its margin measures, at every door
    /// that reads it. The lever edits the stored radii, so a definite
    /// refusal read at rest ends in it too.
    #[must_use]
    pub const fn sized(self) -> SizedDecision {
        let (lever, size) = match self {
            Self::Tube => (
                "reshape the torus so its tube is clearly thicker than the tolerance",
                "tube radius",
            ),
            Self::Ring => (
                "make the tube radius clearly smaller than the ring radius",
                "difference between the radii",
            ),
        };
        SizedDecision {
            lever,
            size,
            passes: SizedPass::Positive,
            side: RefusedSide::Lever,
            no_size: None,
        }
    }

    /// The decided refusal as a clause about `whose` torus, with no
    /// colon or dash of its own.
    #[must_use]
    pub fn refused(self, whose: &str, verdict: Refused) -> String {
        let margin = verdict.margin().readable();
        match (self, verdict) {
            (Self::Tube, Refused::Zero(_)) => {
                format!("{whose} tube radius is not shown above zero (margin {margin} m)")
            }
            (Self::Tube, Refused::Negative { .. }) => {
                format!("{whose} tube radius is below zero (margin {margin} m)")
            }
            (Self::Ring, Refused::Zero(_)) => format!(
                "{whose} tube radius is not shown smaller than its ring's (margin {margin} m)"
            ),
            (Self::Ring, Refused::Negative { .. }) => {
                format!("{whose} tube radius is larger than its ring's (margin {margin} m)")
            }
        }
    }
}

/// **A torus decided outside one half of its ring convention**: the half
/// and its decided verdict, carried from the door that decides it to the
/// one that renders it. Its `Display` is the payload alone, the half's
/// clause ([`Self::said`]); read at a door it ends in the half's one
/// lever ([`Self::recourse`]). Tier 3's check 1 is its door
/// (`topo`'s `ValidationError::DegenerateTorus`); every torus a producer
/// mints holds a ring ([`geom::RingTorus`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TorusRefusal {
    /// The half that refused.
    pub convention: TorusConvention,
    /// How it refused.
    verdict: Refused,
}

impl TorusRefusal {
    /// A torus decided outside `convention`'s half on `verdict`.
    #[must_use]
    pub const fn decided(convention: TorusConvention, verdict: Refused) -> Self {
        Self {
            convention,
            verdict,
        }
    }

    /// The refused arm the verdict carries.
    #[must_use]
    pub fn arm(&self) -> RefusedArm<'_> {
        self.verdict.arm()
    }

    /// **The refusal's one ending at the door `at` reads it**: its half's
    /// sized decision on its arm ([`TorusConvention::sized`]). A holder
    /// that ends a torus refusal in its own words reads its ending here.
    #[must_use]
    pub fn recourse(&self, at: impl Into<crate::recourse::ReadAt>) -> String {
        self.convention.sized().recourse(self.arm(), at)
    }

    /// **The refusal said about `whose` torus, ended at the door `at`
    /// reads it**: the half in its own words ([`TorusConvention::refused`]),
    /// ended by [`Self::recourse`]; the clause alone where `at` is `None`,
    /// as a `Display` writes it.
    #[must_use]
    pub fn said(&self, whose: &str, at: Option<crate::recourse::ReadAt>) -> String {
        let clause = self.convention.refused(whose, self.verdict);
        match at {
            Some(at) => format!("{clause}. {}", self.recourse(at)),
            None => clause,
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<crate::recourse::ReadAt>,
    ) -> core::fmt::Result {
        f.write_str(&self.said("a torus's", at))
    }
}

crate::ended_by_write!(TorusRefusal);

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use geom_core::{Band, MarginDiag};

    use super::TorusConvention;
    use crate::recourse::{Classified, Refused};

    /// **A zero verdict prints its reading and names no shape**: a
    /// positive difference inside the zero band does not make a horn,
    /// nor does a positive tube radius inside it make no tube, so the
    /// clause says only what the band did, and an exact zero reads `0`.
    /// A negative verdict was decided, and says what it decided.
    #[test]
    fn a_zero_verdict_prints_its_reading() {
        let band = Band::new(1e-9, 1e-8).expect("a valid band");
        let zero = |m| {
            Refused::Zero(Classified {
                margin: MarginDiag::value(m),
                band,
            })
        };
        let negative = Refused::Negative {
            margin: MarginDiag::value(-0.5),
        };
        let whose = "a torus face's";
        let rows = [
            (
                TorusConvention::Tube.refused(whose, zero(5e-10)),
                "a torus face's tube radius is not shown above zero (margin 5e-10 m)",
            ),
            (
                TorusConvention::Tube.refused(whose, zero(0.0)),
                "a torus face's tube radius is not shown above zero (margin 0 m)",
            ),
            (
                TorusConvention::Tube.refused(whose, zero(-0.0)),
                "a torus face's tube radius is not shown above zero (margin 0 m)",
            ),
            (
                TorusConvention::Ring.refused(whose, zero(5e-10)),
                "a torus face's tube radius is not shown smaller than its ring's (margin 5e-10 m)",
            ),
            (
                TorusConvention::Tube.refused(whose, negative),
                "a torus face's tube radius is below zero (margin -0.5 m)",
            ),
            (
                TorusConvention::Ring.refused(whose, negative),
                "a torus face's tube radius is larger than its ring's (margin -0.5 m)",
            ),
        ];
        for (got, want) in rows {
            assert_eq!(got, want);
            assert_eq!(
                crate::recourse::repeated_words(&got),
                Vec::<String>::new(),
                "a word said twice: {got}"
            );
        }
    }
}
