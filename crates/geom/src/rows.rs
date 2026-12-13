//! **The row registry of geom's funnel bundles**: the rows every reader
//! of the spiric regime ([`crate::spiric_regime`]) decides under, and
//! the rows a radius, a ring or a spindle sheet is minted under, held here alone, as
//! `geom_brep::rows`, `topo::rows` and `sweep::rows` hold their crates'.
//!
//! - **The bundle types live here, their constructors private to this
//!   module**: [`SpiricRegimeSites`] and [`RadiusSite`] are minted only
//!   by their enums ([`SpiricReader::sites`], [`RadiusMint::site`]),
//!   which are the registries of who reads or mints each.
//! - **[`ROSTER`] is read off the enums' variants**, so it has no hand-kept
//!   list, and a `const` assertion fails this crate's build on a name used
//!   twice ([`geom_core::rows::first_shared_in`]). editor-core's tree-wide
//!   test walks this roster with every other crate's.
//!
//! The enums spell their callers' row names (`topo`'s, `geom-brep`'s) as
//! strings only: those names are global to the `k_stats` stream and the
//! ledger already, and this crate depends on nothing of its callers to
//! hold them.

use geom_core::rows::str_eq;
use strum::VariantArray as _;

/// **The ring convention's ring half's row**, `R − r > 0`: the one row a
/// ring's mint decides it under ([`RingTorus::of`](crate::surfaces::RingTorus::of)),
/// whichever producer mints. The tube half is a radius, decided under
/// its producer's row ([`RadiusMint`]).
pub const RING_ROW: &str = "ring_torus_convention";

/// **The site names one reader of [`spiric_regime`](crate::curves::spiric_regime) decides under**, so a
/// refusal and its `k_stats` stream name the reading that met them:
/// three distinct names, one per margin.
/// Minted only by its reader ([`SpiricReader::sites`]), so no two readers
/// share a name ([`ROSTER`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpiricRegimeSites {
    off_axis: &'static str,
    two_ovals: [&'static str; 2],
}

impl SpiricRegimeSites {
    /// The rows for the offset off zero (`off_axis`) and the two-oval
    /// margin's far and floor rows ([`geom_core::k_stats::decide_across`]).
    /// Private to this module: a reader names its rows at
    /// [`SpiricReader::sites`], and no code mints a bundle elsewhere, this
    /// crate's included.
    ///
    /// # Panics
    ///
    /// Where two of the names are equal: each names its own margin. In a
    /// `const` item the panic is a compile error.
    #[must_use]
    const fn rows_as(off_axis: &'static str, far: &'static str, floor: &'static str) -> Self {
        assert!(
            !str_eq(off_axis, far) && !str_eq(off_axis, floor) && !str_eq(far, floor),
            "a spiric regime's three rows need three names"
        );
        Self {
            off_axis,
            two_ovals: [far, floor],
        }
    }
}

impl SpiricRegimeSites {
    /// The reader's three rows: off the axis, then the two-oval margin's
    /// far and floor rows.
    #[must_use]
    pub(crate) const fn rows(self) -> [&'static str; 3] {
        [self.off_axis, self.two_ovals[0], self.two_ovals[1]]
    }
}

/// **Every reader of [`spiric_regime`](crate::curves::spiric_regime)**, each with its own rows
/// ([`Self::sites`]): a new reader is a variant here, which the roster
/// ([`ROSTER`]) reads off this enum, so its names are
/// checked against every other reader's when this crate compiles.
///
/// **This enum is the registry of who reads the spiric regime.** It spells
/// its callers' row names, `topo`'s and `geom-brep`'s, as strings only:
/// those names are global to the `k_stats` stream and the ledger
/// (`docs/predicate-dimension-audit.md`) already, and this crate depends
/// on nothing of its callers to hold them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::VariantArray)]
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
    /// The reader's rows.
    #[must_use]
    pub const fn sites(self) -> SpiricRegimeSites {
        match self {
            Self::Mint => SpiricRegimeSites::rows_as(
                "spiric_off_axis",
                "spiric_two_ovals",
                "spiric_two_ovals_floor",
            ),
            Self::BooleanRider => SpiricRegimeSites::rows_as(
                "bool_rider_spiric_off_axis",
                "bool_rider_spiric_regime",
                "bool_rider_spiric_regime_floor",
            ),
            Self::PlaneTorus => SpiricRegimeSites::rows_as(
                "pt_spiric_off_axis",
                "pt_spiric_two_ovals",
                "pt_spiric_two_ovals_floor",
            ),
            Self::CurveFace => SpiricRegimeSites::rows_as(
                "curve_face_pose_spiric_off_axis",
                "curve_face_pose_spiric_two_ovals",
                "curve_face_pose_spiric_two_ovals_floor",
            ),
        }
    }
}

impl SpiricRegimeSites {
    /// The offset-off-zero row.
    #[must_use]
    pub(crate) const fn off_axis(self) -> &'static str {
        self.off_axis
    }

    /// The two-oval margin's far and floor rows.
    #[must_use]
    pub(crate) const fn two_ovals(self) -> [&'static str; 2] {
        self.two_ovals
    }
}

/// **The row one producer decides a cylinder's or a sphere's radius, or
/// a torus's tube, positive under** ([`Radius::of`](crate::surfaces::Radius::of),
/// [`RingTorus::of`](crate::surfaces::RingTorus::of)): the margin is the
/// radius, meters. Minted only by its producer
/// ([`RadiusMint::site`]), so no two producers share a name ([`ROSTER`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RadiusSite(&'static str);

impl RadiusSite {
    /// The row named `name`. Private to this module: a producer names
    /// its row at [`RadiusMint::site`], and no code mints a site
    /// elsewhere, this crate's included.
    const fn rows_as(name: &'static str) -> Self {
        Self(name)
    }

    /// The row.
    #[must_use]
    pub const fn row(self) -> &'static str {
        self.0
    }
}

/// **Every producer that mints a radius under a row of its own**
/// ([`Self::site`]); the rest mint under the convention's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::VariantArray)]
pub enum RadiusMint {
    /// The convention's own row, where a surface is stated: a sweep, an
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
    /// `sweep`'s blend, predicate 3 on a straight spine: the ball's
    /// radius `r` is the margin `(1 − r·κ)·r` at `κ = 0`, so the
    /// decision that the ball's centre path does not fold is the band
    /// cylinder's radius decided positive.
    BlendSpine,
}

impl RadiusMint {
    /// The producer's row.
    #[must_use]
    pub const fn site(self) -> RadiusSite {
        match self {
            Self::Convention => RadiusSite::rows_as("surface_radius_positive"),
            Self::TorusTube => RadiusSite::rows_as("torus_tube_positive"),
            Self::Offset => RadiusSite::rows_as("offset_radius_floor"),
            Self::RevolveVertex => RadiusSite::rows_as("axis_vertex_radius"),
            Self::BlendSpine => RadiusSite::rows_as("fillet3_spine_regularity"),
        }
    }
}

const RADII: &[RadiusMint] = RadiusMint::VARIANTS;

/// Every radius producer's row ([`RadiusMint::site`], over every
/// variant).
pub const RADIUS_ROWS: [&str; RADII.len()] = {
    let mut out = [""; RADII.len()];
    let mut i = 0;
    while i < RADII.len() {
        out[i] = RADII[i].site().row();
        i += 1;
    }
    out
};

const SPIRICS: &[SpiricReader] = SpiricReader::VARIANTS;

/// How many rows the readers name.
const COUNT: usize = 3 * SPIRICS.len();

/// Every spiric reader's three rows.
const ROWS: [&str; COUNT] = {
    let mut out = [""; COUNT];
    let mut j = 0;
    while j < SPIRICS.len() {
        let rows = SPIRICS[j].sites().rows();
        let mut k = 0;
        while k < 3 {
            out[3 * j + k] = rows[k];
            k += 1;
        }
        j += 1;
    }
    out
};

const ENDS: &[crate::surfaces::SpindleEnd] =
    <crate::surfaces::SpindleEnd as strum::VariantArray>::VARIANTS;

/// Every end's row a spindle sheet is minted under
/// ([`SpindleEnd::row`](crate::surfaces::SpindleEnd::row), over every
/// variant).
pub const SHEET_ROWS: [&str; ENDS.len()] = {
    let mut out = [""; ENDS.len()];
    let mut i = 0;
    while i < ENDS.len() {
        out[i] = ENDS[i].row();
        i += 1;
    }
    out
};

/// **Every reader's rows, as the roster every crate's registry gives**:
/// the spiric readers' rows, then the radius witness's, then the ring's,
/// then the sheet's.
pub const ROSTER: &[&[&str]] = &[&ROWS, &RADIUS_ROWS, &[RING_ROW], &SHEET_ROWS];

const _: () = assert!(
    geom_core::rows::first_shared_in(ROSTER).is_none(),
    "two rows of the ring convention, the spiric regime or the radius witness share a name"
);

#[cfg(test)]
mod tests {
    use super::{COUNT, ROWS, SpiricRegimeSites};

    /// **The roster holds every reader's rows**, none empty.
    #[test]
    fn the_roster_holds_every_readers_rows() {
        assert_eq!(COUNT, 4 * 3, "four spiric readers");
        assert!(ROWS.iter().all(|r| !r.is_empty()), "{ROWS:?}");
        assert!(ROWS.contains(&"pt_spiric_two_ovals_floor"), "{ROWS:?}");
    }

    /// **A reader's three regime rows need three names**: one name on
    /// two margins would merge them in the `k_stats` stream.
    #[test]
    #[should_panic(expected = "three rows need three names")]
    fn spiric_regime_sites_refuse_a_shared_name() {
        let shared = std::hint::black_box("shared");
        let _ = SpiricRegimeSites::rows_as(shared, shared, "floor");
    }
}
