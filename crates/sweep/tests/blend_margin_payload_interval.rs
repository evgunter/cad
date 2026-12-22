//! The blend battery's definite refusals at the CERTIFIED scalar
//!: what the margin payload says when the margin
//! is an enclosure.
//!
//! At `f64` a margin is one number and a refusal can report it as one
//! number without lying. At the interval scalar it is an ENCLOSURE, and
//! a payload that reports one endpoint of it says something the
//! classifier never saw — the shape this lane exists to catch. The rows
//! below take one predicate through each of its two definite outcomes
//! at `T = Interval` and read the payload back. Both report as the
//! ENCLOSURE they are — a thin one included, because that is what this
//! scalar's own `sign_within` calls a point bracket (E3 review item 1:
//! the spelling is the scalar's, not the bracket's width's), and a
//! wide one because no single endpoint of it is a number anything
//! measured.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod certified {
    use crate::common::approx::band;
    use geom_core::{ErrorTextReading, Interval, MarginDiag, Real, Sign};
    use sweep::blend::BlendError;
    use sweep::blend::battery::spine_regularity;
    use sweep::blend::surgery::ring_clearance_for_tests as ring_clearance;
    use topo::FaceKey;

    /// A THIN enclosure — a point bracket, which is what an exact
    /// datum is at this scalar — still reports as an ENCLOSURE, with
    /// `lo == hi`.
    ///
    /// This is the scalar's own spelling, not a width test:
    /// `Interval::sign_within` reports a point bracket it cannot
    /// classify as `Enclosure { lo: m, hi: m }` while `f64`'s reports
    /// it as `Value(m)`, and a definite payload has to say what its
    /// own scalar would have said or the two halves of one predicate's
    /// vocabulary disagree about one reading (E3 review item 1, and
    /// `review_fillet_e3_probes`'s first row is the same property from
    /// the other side).
    #[test]
    fn a_point_bracket_margin_reports_as_a_thin_enclosure() {
        let err = ring_clearance(
            FaceKey::default(),
            sweep::blend::Convexity::Convex,
            Interval::from_f64(-0.05),
            band(),
        )
        .expect_err("a ring inside the trimline refuses");
        match err {
            BlendError::RingClearance { margin, .. } => {
                assert_eq!(
                    margin.predicate,
                    sweep::blend::BlendDecision::RingClearance.key()
                );
                assert_eq!(margin.sign, Sign::Negative);
                assert_eq!(
                    margin.reading,
                    MarginDiag::enclosure(-0.05, -0.05),
                    "the interval scalar spells a point bracket as a thin enclosure"
                );
                assert_eq!(
                    margin.reading.diagnostic_f64_for_error_text().value(),
                    None,
                    "and the accessor answers for the shape, not for the width"
                );
            }
            other => panic!(
                "expected RingClearance, got {other_at}",
                other_at = other.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }

    /// A WIDE enclosure reports as the bracket it is. This is the row
    /// the projection could not carry: `lo()` alone would have said
    /// `-0.2` — a number the classifier never held — and would have
    /// been indistinguishable from a point margin of `-0.2`.
    #[test]
    fn a_wide_enclosure_margin_reports_as_an_enclosure_and_not_an_endpoint() {
        let wide = Interval::from_bounds(-0.2, -0.05);
        let err = ring_clearance(
            FaceKey::default(),
            sweep::blend::Convexity::Convex,
            wide,
            band(),
        )
        .expect_err("an enclosure wholly below zero refuses definitely");
        match err {
            BlendError::RingClearance { margin, .. } => {
                assert_eq!(margin.sign, Sign::Negative);
                assert_eq!(
                    margin.reading,
                    MarginDiag::enclosure(-0.2, -0.05),
                    "the payload is the enclosure the classifier judged"
                );
                assert_eq!(
                    margin.reading.diagnostic_f64_for_error_text().value(),
                    None,
                    "no single number is this reading, and the accessor says so"
                );
                let text = margin.to_string();
                assert!(
                    text.contains("enclosure [-2e-1, -5e-2]"),
                    "the rendering names the bracket: {text}"
                );
            }
            other => panic!(
                "expected RingClearance, got {other_at}",
                other_at = other.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }

    /// The same two shapes reach a second predicate's payload, so the
    /// property is the payload type's and not one door's: a spine whose
    /// curvature is an enclosure refuses with the enclosure.
    #[test]
    fn a_second_predicate_carries_the_same_enclosure_shape() {
        // `(1 − r·κ)·r` with r = 0.5 exactly and κ = 1/s an enclosure around
        // 4 — definitely past the fold, and definitely wide.
        let kappa = Interval::from_bounds(3.0, 5.0);
        let err = spine_regularity(
            sweep::blend::arms::Spine::Circle(Interval::from_f64(1.0) / kappa),
            geom_core::Size::new(Interval::from_f64(0.5)).unwrap(),
            (sweep::blend::Meet::Edge(topo::EdgeKey::default()), band()),
        )
        .expect_err("a spine curving faster than 1/r folds");
        match err {
            BlendError::SpineIrregular { margin, radius } => {
                assert_eq!(
                    margin.predicate,
                    sweep::blend::BlendDecision::SpineRegularity.key()
                );
                assert_eq!(margin.sign, Sign::Negative);
                assert!(
                    matches!(
                        margin.reading.diagnostic_f64_for_error_text(),
                        ErrorTextReading::Enclosure { .. }
                    ),
                    "a levered enclosure stays one: {:?}",
                    margin.reading
                );
                assert_eq!(margin.reading.diagnostic_f64_for_error_text().value(), None);
                // The companion lever arm is exact here, so the row
                // says nothing about the radius field's own projection.
                assert!((radius - 0.5).abs() < 1e-15);
            }
            other => panic!(
                "expected SpineIrregular, got {other_at}",
                other_at = other.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}
