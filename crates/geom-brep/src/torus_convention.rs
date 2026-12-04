//! **The ring-torus convention `R > r > 0` as a decision** (D3, D4 ¶1
//! (i)/(iv)): its two halves' subjects, which the Boolean's escalation
//! table names. The ring's one mint is `geom`'s ([`geom::RingTorus`]),
//! which names the halves' rows.

/// **A half of the ring-torus convention `R > r > 0`**, as a decision.
/// A torus outside it (no tube, a horn, a spindle) has no
/// representation, so no torus a face holds is outside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "test-support", derive(strum::EnumIter))]
pub enum TorusConvention {
    /// Whether the tube radius is positive at the band
    /// (`torus_tube_positive`).
    Tube,
    /// Whether the tube radius is smaller than the ring radius
    /// (`ring_torus_convention`).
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
}
