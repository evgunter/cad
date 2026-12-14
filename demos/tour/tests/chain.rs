//! `demo_tour::chain`'s tests.

mod tests {
    use demo_tour::chain::{JOINT_SIGMA, bent, census, study};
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
}
