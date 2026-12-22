//! **The decisions geom's shared readings and mints are taken under**: the
//! rows every reader of the spiric regime ([`crate::spiric_regime`])
//! decides under, and the rows a radius and a ring are minted under.
//!
//! - **[`SpiricSite`] holds every reader's three decisions**, so each
//!   reading of the regime names who met it; a reader takes its three from
//!   [`SpiricReader::sites`], the only minter of [`SpiricRegimeSites`],
//!   whose constructor is private to this module.
//! - **[`RadiusMint`] is the producer of a radius**, and the decision it
//!   is minted under.

geom_core::decisions! {
    /// **The ring convention's ring half**, `R − r > 0`: the one decision
    /// a ring's mint takes it under ([`RingTorus::of`](crate::surfaces::RingTorus::of)),
    /// whichever producer mints. The tube half is a radius, decided under
    /// its producer's ([`RadiusMint`]).
    pub enum RingConvention {
        /// `R − r > 0`.
        Ring,
    }
}

geom_core::decisions! {
    /// **The spiric regime's margins, one set for each reader**
    /// ([`SpiricReader`]): the offset off zero, and the two-oval margin's
    /// far and floor rows ([`geom_core::k_stats::decide_across`]).
    pub enum SpiricSite {
        /// [`SpiricReader::Mint`]'s offset off zero.
        MintOffAxis,
        /// [`SpiricReader::Mint`]'s two-oval margin, its far row.
        MintTwoOvals,
        /// [`SpiricReader::Mint`]'s two-oval margin, its floor row.
        MintTwoOvalsFloor,
        /// [`SpiricReader::BooleanRider`]'s offset off zero.
        BooleanRiderOffAxis,
        /// [`SpiricReader::BooleanRider`]'s two-oval margin, its far row.
        BooleanRiderTwoOvals,
        /// [`SpiricReader::BooleanRider`]'s two-oval margin, its floor row.
        BooleanRiderTwoOvalsFloor,
        /// [`SpiricReader::PlaneTorus`]'s offset off zero.
        PlaneTorusOffAxis,
        /// [`SpiricReader::PlaneTorus`]'s two-oval margin, its far row.
        PlaneTorusTwoOvals,
        /// [`SpiricReader::PlaneTorus`]'s two-oval margin, its floor row.
        PlaneTorusTwoOvalsFloor,
        /// [`SpiricReader::CurveFace`]'s offset off zero.
        CurveFaceOffAxis,
        /// [`SpiricReader::CurveFace`]'s two-oval margin, its far row.
        CurveFaceTwoOvals,
        /// [`SpiricReader::CurveFace`]'s two-oval margin, its floor row.
        CurveFaceTwoOvalsFloor,
    }
}

/// **The decisions one reader of [`spiric_regime`](crate::curves::spiric_regime) takes it under**, so a
/// refusal and its `k_stats` stream name the reading that met them: one
/// per margin. Minted only by its reader ([`SpiricReader::sites`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpiricRegimeSites {
    off_axis: SpiricSite,
    two_ovals: [SpiricSite; 2],
}

impl SpiricRegimeSites {
    /// The offset off zero's decision.
    #[must_use]
    pub(crate) const fn off_axis(self) -> SpiricSite {
        self.off_axis
    }

    /// The two-oval margin's far and floor decisions.
    #[must_use]
    pub(crate) const fn two_ovals(self) -> [SpiricSite; 2] {
        self.two_ovals
    }
}

/// **Every reader of [`spiric_regime`](crate::curves::spiric_regime)**, each with its own decisions
/// ([`Self::sites`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpiricReader {
    /// [`Curve3::spiric`](crate::Curve3::spiric)'s mint.
    Mint,
    /// The Boolean's rider, reading a spiric edge against a curved face.
    BooleanRider,
    /// The plane×torus section, choosing the spiric it mints.
    PlaneTorus,
    /// The curve × face table's spiric × plane arm, reading a spiric
    /// span's convention before its pose.
    CurveFace,
}

impl SpiricReader {
    /// The reader's decisions.
    #[must_use]
    pub const fn sites(self) -> SpiricRegimeSites {
        use SpiricSite as S;
        let (off_axis, two_ovals) = match self {
            Self::Mint => (S::MintOffAxis, [S::MintTwoOvals, S::MintTwoOvalsFloor]),
            Self::BooleanRider => (
                S::BooleanRiderOffAxis,
                [S::BooleanRiderTwoOvals, S::BooleanRiderTwoOvalsFloor],
            ),
            Self::PlaneTorus => (
                S::PlaneTorusOffAxis,
                [S::PlaneTorusTwoOvals, S::PlaneTorusTwoOvalsFloor],
            ),
            Self::CurveFace => (
                S::CurveFaceOffAxis,
                [S::CurveFaceTwoOvals, S::CurveFaceTwoOvalsFloor],
            ),
        };
        SpiricRegimeSites {
            off_axis,
            two_ovals,
        }
    }
}

geom_core::decisions! {
    /// **Every producer that mints a radius under a decision of its own**,
    /// which decides a cylinder's or a sphere's radius, or a torus's tube,
    /// positive ([`Radius::of`](crate::surfaces::Radius::of),
    /// [`RingTorus::of`](crate::surfaces::RingTorus::of)); the rest mint
    /// under the convention's. The margin is the radius, meters.
    pub enum RadiusMint {
        /// The convention's own, where a surface is stated: a sweep, an
        /// import, a blend's band.
        Convention,
        /// The ring convention's tube half, where a torus is stated.
        TorusTube,
        /// `geom_brep::offset_surface`: the realized radius `radius + d`, or
        /// a torus's tube `r + d`.
        Offset,
        /// `sweep`'s revolve, classifying a profile vertex against the axis:
        /// its radial coordinate, a cylinder wall's radius where it is
        /// decided positive.
        RevolveVertex,
        /// `sweep`'s blend: a band cylinder's radius, the rolling ball's.
        BlendCylinder,
    }
}

#[cfg(test)]
mod tests {
    use super::{SpiricReader, SpiricSite};

    /// **No two readers of the regime share a decision, and none is
    /// unread**: the four readers' sites are [`SpiricSite`]'s variants,
    /// each once. Red on a reader handed another's decision, or one
    /// decision for two of its margins.
    #[test]
    fn each_spiric_decision_is_one_readers_margin() {
        let read: Vec<SpiricSite> = [
            SpiricReader::Mint,
            SpiricReader::BooleanRider,
            SpiricReader::PlaneTorus,
            SpiricReader::CurveFace,
        ]
        .into_iter()
        .flat_map(|reader| {
            let sites = reader.sites();
            let [far, floor] = sites.two_ovals();
            [sites.off_axis(), far, floor]
        })
        .collect();
        assert_eq!(read, SpiricSite::ALL);
    }
}
