//! **A face narrower than the band is refused before the certificate's
//! corner readings**, by tier 3 or by a distance. The certificate reads a
//! plane corner's leans by their signs alone (`injective`'s
//! `SELF_INTERSECTION_CORNER`), so what refuses such a face is what
//! these rows pin, by kind, at both scalars: red if tier 3 or the
//! distance stops refusing it. No body built here puts the narrow face
//! on the leans' own path.
#![allow(clippy::expect_used, clippy::panic)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::props::CertifiedPolicy;
use crate::test_support_fixtures::prism;
use geom_core::{Band, CertifiedBounds, Tol};

fn tol() -> Tol {
    Tol::witness()
}

/// Half the band's zero, the width the rows read.
fn half_a_band() -> f64 {
    0.5 * Band::linear(tol()).expect("the witness band").zero()
}

/// **A spike whose far ends are half a band apart, joined by no edge, is
/// refused by tier 3 as a lamina wedge**: a prism over a profile whose
/// spike, `1e-2` long, opens past its far ends into a box, so no edge
/// of the spike's own is shorter than the band. Its two sides meet the
/// box's wall at a wedge that tier 3 reads as a lamina's.
#[test]
fn a_spike_half_a_band_wide_opening_into_a_box_is_a_lamina_wedge_to_tier_3() {
    fn at<T: CertifiedPolicy + CertifiedBounds + crate::AtRestPolicy>() {
        let (l, w) = (1e-2, half_a_band());
        let profile = [
            (0.0, 0.0),
            (l, 0.0),
            (l, -1e-2),
            (l + 2e-2, -1e-2),
            (l + 2e-2, 1e-2),
            (l, 1e-2),
            (l, w),
        ];
        let p = prism::<T>(&profile, 1e-2, tol());
        let findings = crate::geometric(&p.body, tol())
            .err()
            .expect("tier 3 refuses the spike");
        assert!(
            findings
                .iter()
                .any(|f| matches!(f, crate::ValidationError::LaminaWedge { .. })),
            "{}: a lamina wedge among {findings:?}",
            core::any::type_name::<T>()
        );
    }
    at::<f64>();
    at::<geom_core::interval::Interval>();
}

/// **A face whose cap comes down to half a band off its base is told it
/// crosses, by the distance between them**: a prism over a profile whose
/// top edge dips to a vertex half a band over the base, no edge shorter
/// than a centimetre. The base's wall and the dip's walls do not meet,
/// and the door reads them within the band, at the dip.
#[test]
fn a_cap_half_a_band_off_its_base_is_told_it_crosses_by_their_distance() {
    fn at<T: CertifiedPolicy + CertifiedBounds + crate::AtRestPolicy>() {
        let w = half_a_band();
        let profile = [
            (0.0, 0.0),
            (2e-2, 0.0),
            (2e-2, 1e-2),
            (1e-2, w),
            (0.0, 1e-2),
        ];
        let p = prism::<T>(&profile, 1e-2, tol());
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
            core::any::type_name::<T>(),
            report.verdict
        );
    }
    at::<f64>();
    at::<geom_core::interval::Interval>();
}
