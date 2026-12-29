//! `demo_tour::clevis`'s tests.

mod tests {
    use demo_tour::clevis::{BORE_R, GAP_ROUND, document, fit, stop, with_length};
    use pncad::analysis::{ClearanceEvidence, ClearanceOutcome};
    use pncad::geom_core::Tol;

    /// The stop builds, and with it the assertions `clevis::stop`
    /// makes: the half, its mirror image and the bored part at their
    /// closed forms, the part symmetric about the mirror plane, the pin
    /// where the dimensions put it, and its claimed play.
    #[test]
    fn the_stop_builds_the_mirrored_clevis_and_its_pin() {
        let stop = stop(Tol::witness());
        let names: Vec<_> = stop.bodies.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["clevis", "clevis_pin"]);
    }

    /// **The pin has the gap for play, and not more than there is**: a
    /// claim of all but a hundredth of the difference of the radii
    /// holds, and one of a whole bore's radius is violated, by a pair of
    /// points no nearer than the gap. A refusal is neither, and fails both
    /// halves.
    ///
    /// A hundredth is clear of the band at every ε that the suite runs at.
    /// The bore's radius is sixteen gaps, a play that no pin can have, and
    /// a claim of half as much takes twice as long.
    ///
    /// GAP: work/clear/a-claim-a-little-past-the-gap-between-two-bodies-as-drawn-refuses-by-budget.md:
    /// a claim just past the gap should be the second half, and spends the
    /// pair budget instead.
    #[test]
    fn the_pin_has_the_gap_for_play_and_a_claim_far_past_it_is_violated() {
        let tol = Tol::witness();
        let drawn = document(tol).doc;
        let asked = |play| {
            let doc = with_length(&drawn, "play", play, tol).expect("the claim edits");
            fit(&doc, tol)
        };
        let most = GAP_ROUND * (1.0 - 1e-2);
        assert_eq!(asked(most), ClearanceOutcome::Holds, "a play of {most}");
        let past = asked(BORE_R);
        let ClearanceOutcome::Violated(ClearanceEvidence::Pair(pair)) = &past else {
            panic!("a claim far past the gap is violated by a pair of points: {past:?}");
        };
        assert!(
            pair.distance >= GAP_ROUND - tol.eps(),
            "no two points of them are nearer than the gap, {GAP_ROUND}: {pair:?}"
        );
    }
}
