//! `demo_tour::chain`'s tests.

mod tests {
    use demo_tour::chain::{
        BORE_RADIUS, JOINT_SIGMA, Joint, PIN_RADIUS, RADIUS_TOLERANCE, RUNNING_CLEARANCE, bent,
        census, joint, study,
    };
    use pncad::analysis::{AssertionVerdict, BoxAxis, ParamBox, SymbolicDials, assertion_at};
    use pncad::analysis::{
        ClearanceEvidence, ClearanceMemo, ClearanceOutcome, clearances_at_nominal,
    };
    use pncad::document::{DocEdit, FreeValue, Speaker, Stop, apply};
    use pncad::geom_core::Tol;

    /// **The `⊔` census tells a bent joint from a straight one**: two
    /// links butted end to end share no material at nominal or with
    /// only the base turned, and share some once joint 2 bends either
    /// way. The census looks at every pair in each case, so a joint it
    /// leaves out is clear rather than undecided.
    #[test]
    fn a_bent_joints_links_interfere_and_a_straight_ones_do_not() {
        let tol = Tol::witness();
        let chain = study(2, tol);
        let bend = 3.0 * JOINT_SIGMA;
        for (angles, want, what) in [
            ([0.0, 0.0], vec![], "at nominal"),
            ([bend, 0.0], vec![], "a base turn moves the chain rigidly"),
            ([0.0, bend], vec![2], "joint 2 bent +3σ"),
            ([0.0, -bend], vec![2], "joint 2 bent −3σ"),
        ] {
            let (doc, ev) = bent(&chain, &angles, tol);
            let read = census(&chain, &doc, &ev, tol);
            assert_eq!(
                read.could_not_look, 0,
                "{what}: the census could not look somewhere, so no joint is decided: {read:?}"
            );
            let found: Vec<usize> = read.overlapping.into_iter().collect();
            assert_eq!(
                found, want,
                "{what}: the joints whose two bars share material"
            );
        }
    }

    /// **The pin's claimed clearance is the gap the drawing leaves, and
    /// no more**: a claim of the whole gap holds and one past it by twice
    /// the escalation band is violated, by a pair that far apart. At the
    /// drawn sizes the gap is the difference of the radii; with the bore
    /// at its smallest and the pin at its largest it is the clearance the
    /// scene claims over every size.
    #[test]
    fn the_joint_holds_its_whole_gap_and_no_more() {
        let tol = Tol::witness();
        let drawn = BORE_RADIUS - PIN_RADIUS;
        let tightest = drawn - 2.0 * RADIUS_TOLERANCE;
        assert!(
            (tightest - RUNNING_CLEARANCE).abs() < 1.0e-12,
            "the scene claims the tightest gap, {tightest:e} m"
        );
        let answer = |least: f64, [bore, pin]: [f64; 2]| {
            let mut doc = joint(least, tol).doc;
            for (name, value) in [("bore_r", bore), ("pin_r", pin)] {
                let var = doc.var_named(name).expect("the radius is declared").into();
                let value = FreeValue::Continuous(value);
                doc = apply(&doc, &DocEdit::SetVarValue { var, value }, tol)
                    .expect("a radius moves")
                    .doc;
            }
            let answers =
                clearances_at_nominal(&doc, &mut ClearanceMemo::new(), None, &Stop::default(), tol)
                    .expect("nothing stops the run");
            answers.into_iter().next().expect("one claim").answer
        };
        let past = 2.0 * tol.k() * tol.eps();
        for (gap, radii, what) in [
            (drawn, [BORE_RADIUS, PIN_RADIUS], "as drawn"),
            (
                tightest,
                [
                    BORE_RADIUS - RADIUS_TOLERANCE,
                    PIN_RADIUS + RADIUS_TOLERANCE,
                ],
                "at the tightest sizes",
            ),
        ] {
            assert_eq!(
                answer(gap, radii),
                ClearanceOutcome::Holds,
                "{what}: the whole gap"
            );
            let beyond = answer(gap + past, radii);
            let ClearanceOutcome::Violated(ClearanceEvidence::Pair(pair)) = &beyond else {
                panic!("{what}: a claim past the gap is violated by a pair: {beyond:?}");
            };
            assert!(
                (pair.distance - gap).abs() < tol.eps(),
                "{what}: the closest pair is the gap apart, {gap:e} m: {pair:?}"
            );
        }
    }

    /// **Over a box of sizes the claim is read over the box, and not as
    /// drawn.** Over a box at the tightest sizes, a claim just under the
    /// drawn gap is violated by a pair the tightest gap apart, though it
    /// holds as drawn.
    ///
    /// The box is a tenth of ε wide because over a wider one the engine
    /// spends its pair budget and refuses, minutes later. So only the
    /// claim that holds is asked over the shop's whole tolerances
    /// (`chain::fit_narration`).
    /// GAP: work/clear/a-lower-bound-that-fails-all-over-a-leaf-refuses-by-budget-unless-the-leaf-is-a-point.md
    #[test]
    fn a_claim_that_holds_as_drawn_is_violated_over_the_tightest_sizes() {
        let tol = Tol::witness();
        let drawn = BORE_RADIUS - PIN_RADIUS;
        let tightest = drawn - 2.0 * RADIUS_TOLERANCE;
        let Joint { doc, assertion } = joint(drawn - 0.1 * RADIUS_TOLERANCE, tol);
        let as_drawn =
            clearances_at_nominal(&doc, &mut ClearanceMemo::new(), None, &Stop::default(), tol)
                .expect("nothing stops the run");
        assert_eq!(as_drawn[0].answer, ClearanceOutcome::Holds, "as drawn");
        let width = 0.1 * tol.eps();
        let tight = [
            ("bore_r", -RADIUS_TOLERANCE, width - RADIUS_TOLERANCE),
            ("pin_r", RADIUS_TOLERANCE - width, RADIUS_TOLERANCE),
        ]
        .map(|(name, lo, hi)| {
            let var = doc.var_named(name).expect("the radius is declared");
            (var, BoxAxis::Varying { lo, hi })
        });
        let over = assertion_at(
            &doc,
            assertion,
            &ParamBox::from_axes(tight.into_iter().collect()),
            SymbolicDials::default(),
            &Stop::default(),
            tol,
        )
        .expect("nothing stops the run");
        let Some(AssertionVerdict::Clearance(report)) = &over else {
            panic!("the claim is a clearance: {over:?}");
        };
        let answer = ClearanceOutcome::of(report.verdict(), Speaker::of(&doc));
        let ClearanceOutcome::Violated(ClearanceEvidence::Pair(pair)) = &answer else {
            panic!("the box violates the claim by a pair: {answer:?}");
        };
        assert!(
            (pair.distance - tightest).abs() < tol.eps(),
            "the pair is the tightest gap apart, {tightest:e} m: {pair:?}"
        );
    }
}
