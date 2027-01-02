//! `demo_tour::chaintol`'s tests.

mod tests {
    use demo_tour::chain::{
        CERTIFIED_PIN_BOX, LINKS, PIN_RADIUS, study, study_without_its_product,
    };
    use demo_tour::chaintol::*;
    use pncad::analysis::{AnalysisPolicy, BoxAxis, ParamBox, SymbolicDials, analyzed_box};
    use pncad::document::{
        CancelToken, CheckEvidence, ChecksConfig, EvalOptions, Evaluation, Stop, evaluate,
        run_checks,
    };
    use pncad::geom_core::{Interval, Sym, Tol};
    use std::sync::Arc;

    /// The options that hold every joint of `chain` between `lo` and `hi`.
    fn joints_over(chain: &demo_tour::chain::Chain, (lo, hi): (f64, f64)) -> EvalOptions {
        let analyzed = analyzed_box(&chain.doc, &AnalysisPolicy::default());
        let over = |&joint| (joint, BoxAxis::Varying { lo, hi });
        let axes = ParamBox::of(&analyzed).axes().keys().map(over).collect();
        EvalOptions {
            param_box: Some(Arc::new(ParamBox::from_axes(axes))),
            ..EvalOptions::default()
        }
    }

    /// **The whole product is not one shape about the nominal**, which is why
    /// the study is driven without it ([`study_without_its_product`]). Two
    /// solids of it cross at every angle, the pins and the bar. At the nominal the
    /// target is the tip pin beside that, a coincidence that nothing states, and
    /// a member off it reports none and leaves another record. Red where the
    /// study's product comes to fit, and its document can be driven whole.
    #[test]
    fn the_whole_product_is_not_one_shape_about_the_nominal() {
        let tol = Tol::witness();
        let chain = study(1, tol);
        let product = chain.doc.product().expect("the study has a product");
        let product = chain.doc.operation_of(product).expect("a node makes it");
        let member = |at: f64| {
            let opts = joints_over(&chain, (at, at));
            let ev: Evaluation<f64> =
                evaluate(&chain.doc, None, &CancelToken::new(), &opts, tol).expect("it runs");
            let (config, stop) = (ChecksConfig::default(), Stop::default());
            let said = run_checks(&chain.doc, &ev, &config, &stop, tol).expect("it is checked");
            let count = |of: fn(&CheckEvidence) -> bool| {
                said.findings.iter().filter(|f| of(&f.evidence)).count()
            };
            let coincide = count(|e| matches!(e, CheckEvidence::UnprovenCoincidence { .. }));
            let cross = count(|e| matches!(e, CheckEvidence::Interference { .. }));
            let read = ev.stand(product).expect("the product stands");
            let read: Vec<_> = (read.verdicts().iter())
                .map(|v| (v.predicate, v.sign))
                .collect();
            ((coincide > 0, cross > 0), read)
        };
        let (nominal, turned) = (member(0.0), member(0.015));
        assert_eq!(nominal.0, (true, true), "at the nominal");
        assert_eq!(turned.0, (false, true), "0.015 rad off it");
        assert_ne!(nominal.1, turned.1, "one record");
    }

    /// **A box about the nominal does not certify the whole product**, a
    /// ten-millionth of a radian either way. A minute, since the target and the tip pin nearly
    /// coincide over it
    /// (`work/boxwidth/parts-that-nearly-coincide-over-a-box-cost-a-minute-and-a-half-to-leave-undecided.md`),
    /// so it runs in the nightly.
    #[test]
    fn a_box_about_the_nominal_leaves_the_whole_product_open() {
        let tol = Tol::witness();
        let chain = study(1, tol);
        let opts = joints_over(&chain, (-1e-7, 1e-7));
        let dials = SymbolicDials::default();
        let read = || {
            let ev: Evaluation<Sym<Interval>> =
                evaluate(&chain.doc, None, &CancelToken::new(), &opts, tol).expect("it runs");
            let open = |id| ev.stand(id).map_or(0, |read| read.escalations().len());
            chain.doc.ids().into_iter().map(open).sum::<usize>()
        };
        let (open, _) = pncad::geom_core::sym::with_session_retry(
            dials.budget(),
            dials.rules,
            dials.retry,
            read,
        );
        assert!(open > 0, "the product certifies about the nominal");
    }

    /// **Every link count certifies the whole study**, at the ambient
    /// ε (`ci.yml` runs this row at the default): the module header's
    /// table, executed outside the narration so a run at another ε row
    /// asks it too.
    #[test]
    fn the_whole_study_certifies_at_every_link_count() {
        let tol = Tol::witness();
        for links in 1..=LINKS {
            let built = study_without_its_product(links, tol);
            let row = sym_leaf(links, &built.doc, tol);
            assert!(
                row.certifies,
                "{links} link(s) at ε = {}: the whole study refuses: {:?}",
                tol.eps(),
                row.first
            );
        }
    }

    /// **The drive over the whole study splits as the header's table
    /// says, at two to four links** ([`DRIVE_AT_THE_STUDY`], asserted at
    /// the default ε inside [`drive_and_report`]). Minutes per link
    /// count, so it runs in the nightly; the cell runs the one-link
    /// drive.
    #[test]
    fn the_drive_over_the_whole_study_splits_as_pinned() {
        let tol = Tol::witness();
        for links in 2..=LINKS {
            drive_and_report(links, tol);
        }
    }

    /// **The tip's certified enclosure over the whole study is the
    /// worst-case lever sum, and past the 1 mm band**: across the chain
    /// the pins run `1 : 3 : 6 : 10` to first order, and the tip's half-width is wider
    /// than the asserted band, which is why the drive finds VIOLATED
    /// leaves from two links on (the module header's drive table).
    #[test]
    fn the_whole_studys_pin_enclosures_are_the_lever_sum() {
        let tol = Tol::witness();
        let boxes = certified_pin_boxes(LINKS, tol);
        let unit = boxes[1].1;
        for (k, (_, across)) in boxes.iter().enumerate().skip(1) {
            let lever = (k * (k + 1) / 2) as f64;
            assert!(
                // To first order: each joint's swing is a sine of its
                // angle, so the outer pins fall short of the linear sum
                // by a part in a thousand at `3σ`.
                (across / unit - lever).abs() <= 1.0e-2 * lever,
                "pin {}'s certified half-width across the chain is {across:e} m, {} of pin \
                 2's; the worst-case lever sum is {lever}",
                k + 1,
                across / unit
            );
        }
        let tip = boxes[LINKS].1;
        assert!(
            tip > demo_tour::chain::POSITION_BOUND,
            "the tip's certified half-width {tip:e} m is past the 1 mm band"
        );
        assert!(tip > PIN_RADIUS, "and wider than the pin itself");
        assert_eq!(boxes.len(), CERTIFIED_PIN_BOX.len());
    }
}
