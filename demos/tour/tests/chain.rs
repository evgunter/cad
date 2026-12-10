//! `demo_tour::chain`'s tests.

mod tests {
    use demo_tour::chain::{Chain, JOINT_SIGMA, joint_name, overlapping_joints, study};
    use pncad::document::{
        CancelToken, DocEdit, EvalOptions, Evaluation, FreeValue, ProfileDoc, apply, evaluate,
    };
    use pncad::geom_core::Tol;

    /// The census's answer on `chain` with its joints at `angles`
    /// (joint 1 first).
    fn census_at(chain: &Chain, angles: [f64; 2], tol: Tol) -> std::collections::BTreeSet<usize> {
        let mut doc: ProfileDoc = chain.doc.clone();
        for (k, angle) in (1..).zip(angles) {
            let var = doc
                .var_named(joint_name(k).as_str())
                .expect("every joint is declared");
            doc = apply(
                &doc,
                &DocEdit::SetVarValue {
                    var: var.into(),
                    value: FreeValue::Continuous(angle),
                },
                tol,
            )
            .expect("a joint moves to an angle")
            .doc;
        }
        let ev: Evaluation<f64> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        overlapping_joints(chain, &doc, &ev, tol)
    }

    /// **The `⊔` census tells a bent joint from a straight one**: two
    /// links butted end to end touch at nominal and overlap once joint 2
    /// bends either way, while turning the whole chain at the base
    /// (joint 1) bends nothing.
    #[test]
    fn a_bent_joints_links_overlap_and_a_straight_ones_touch() {
        let tol = Tol::witness();
        let chain = study(2, tol);
        let bend = 3.0 * JOINT_SIGMA;
        for (angles, want, what) in [
            (
                [0.0, 0.0],
                vec![],
                "at nominal the two bars touch and do not overlap",
            ),
            ([bend, 0.0], vec![], "a base turn moves the chain rigidly"),
            ([0.0, bend], vec![2], "joint 2 bent +3σ"),
            ([0.0, -bend], vec![2], "joint 2 bent −3σ"),
        ] {
            let found: Vec<usize> = census_at(&chain, angles, tol).into_iter().collect();
            assert_eq!(found, want, "{what}: the joints whose links overlap");
        }
    }
}
