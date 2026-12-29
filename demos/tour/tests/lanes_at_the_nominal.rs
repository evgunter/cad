//! **The tour's driven witnesses record alike in both lanes at the
//! nominal** (ERROR-DESIGN E6): each document the tour drives, its `f64`
//! witness against its replay on the zero-width box at the nominal, at
//! the scalar the drive's leaves run at. The kernel's corpus is held the
//! same way in `crates/editor-core`; these are the documents only the
//! tour builds.

mod tests {
    use demo_tour::chain::{LINKS, study};
    use demo_tour::plate::{
        RADIUS_SIGMA, SPACING_HALF_WIDTH, WEB_BOUND, cut_plate, plate, real_study,
    };
    use pncad::analysis::{AnalysisPolicy, DriveConfig, analyzed_box, lanes_at_the_nominal};
    use pncad::document::ProfileDoc;
    use pncad::geom_core::Tol;

    /// The first node the two records hold differently and what the
    /// comparison of its records reads, if one does.
    fn parts(doc: &ProfileDoc, tol: Tol) -> Option<String> {
        let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
        let lanes = lanes_at_the_nominal(doc, &analyzed, &DriveConfig::default(), tol)
            .expect("the witness builds");
        lanes.first.map(|first| format!("{first:?}"))
    }

    /// **The plate studies and the chain record alike at the nominal**:
    /// the real study, the study's plate and its cut twin, and the chain
    /// at every link count.
    #[test]
    fn the_tours_driven_witnesses_record_alike_at_the_nominal() {
        let tol = Tol::witness();
        let mut docs = vec![
            ("the real study", real_study(tol).doc),
            (
                "the study's plate",
                plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol).doc,
            ),
            (
                "the cut plate",
                cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol).doc,
            ),
        ];
        for links in 1..=LINKS {
            docs.push(("the chain", study(links, tol).doc));
        }
        for (name, doc) in &docs {
            assert_eq!(parts(doc, tol), None, "{name}: the two lanes part");
        }
    }
}
