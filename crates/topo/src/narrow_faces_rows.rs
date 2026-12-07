//! **A face narrower than the band is refused before the certificate's
//! corner readings**, by tier 3 or by a distance. The certificate reads a
//! plane corner's leans by their signs alone (`injective`'s
//! `SELF_INTERSECTION_CORNER`), so what refuses such a face is what
//! these rows pin, by kind, at both scalars: red if tier 3 or the
//! distance stops refusing it. No body built here puts the narrow face
//! on the leans' own path.
#![allow(clippy::expect_used)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures::prism;
use geom_core::{Band, Tol};

fn tol() -> Tol {
    Tol::witness()
}

/// Half the band's zero, the width the rows read.
fn half_a_band() -> f64 {
    0.5 * Band::linear(tol()).expect("the witness band").zero()
}

/// A spike `1e-2` long, its far ends half a band apart and joined by no
/// edge: past them the profile opens into a box.
fn spike_into_a_box() -> [(f64, f64); 7] {
    let (l, w) = (1e-2, half_a_band());
    [
        (0.0, 0.0),
        (l, 0.0),
        (l, -1e-2),
        (l + 2e-2, -1e-2),
        (l + 2e-2, 1e-2),
        (l, 1e-2),
        (l, w),
    ]
}

/// A top edge dipping to a vertex half a band over the base, no edge
/// shorter than a centimetre.
fn dip_to_the_base() -> [(f64, f64); 5] {
    let w = half_a_band();
    [
        (0.0, 0.0),
        (2e-2, 0.0),
        (2e-2, 1e-2),
        (1e-2, w),
        (0.0, 1e-2),
    ]
}

/// The two rows at one scalar `$t`, named `$name` in their messages.
macro_rules! narrow_faces_at {
    ($t:ty, $name:literal) => {{
        let p = prism::<$t>(&spike_into_a_box(), 1e-2, tol());
        let findings = crate::geometric(&p.body, tol())
            .err()
            .expect("tier 3 refuses the spike");
        assert!(
            findings
                .iter()
                .any(|f| matches!(f, crate::ValidationError::LaminaWedge { .. })),
            "{}: a lamina wedge among {findings:?}",
            $name
        );
        let p = prism::<$t>(&dip_to_the_base(), 1e-2, tol());
        let geometric = crate::geometric(&p.body, tol()).expect("tier 3 passes the dip");
        let band = Band::linear(tol()).expect("the witness band");
        let report = embedded(
            &geometric,
            p.body.faces().map(|(k, _)| k).collect(),
            band,
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        let base = p.side_faces[0];
        let dip = [p.side_faces[2], p.side_faces[3]];
        assert!(
            matches!(
                &report.verdict,
                Embedding::Crosses(c)
                    if (c.faces.0 == base && dip.contains(&c.faces.1)
                        || c.faces.1 == base && dip.contains(&c.faces.0))
                        && c.distance <= band.zero()
            ),
            "{}: the base and a dip's wall within the band: {:?}",
            $name,
            report.verdict
        );
    }};
}

/// **A spike whose far ends are half a band apart, joined by no edge,
/// is refused by tier 3 as a lamina wedge** ([`spike_into_a_box`] as a
/// prism): no edge of the spike's own is shorter than the band. **A face
/// whose cap comes down to half a band off its base is told it crosses,
/// by the distance between them** ([`dip_to_the_base`] as a prism): the
/// base's wall and the dip's walls do not meet, and the door reads them
/// within the band at the dip. Both scalars.
#[test]
fn a_face_narrower_than_the_band_is_refused_by_tier_3_or_by_a_distance() {
    narrow_faces_at!(f64, "f64");
    narrow_faces_at!(geom_core::interval::Interval, "Interval");
}
