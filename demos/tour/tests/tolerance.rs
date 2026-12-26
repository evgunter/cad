//! `demo_tour::tolerance`'s tests.

mod tests {
    use demo_tour::plate::{Plate, RADIUS_SIGMA, SPACING_HALF_WIDTH, WEB_BOUND};
    use demo_tour::tolerance::jig_study;
    use pncad::analysis::{AnalysisPolicy, McConfig, analyzed_box, monte_carlo};
    use pncad::document::{CancelToken, EvalOptions, ValuePayload, evaluate};
    use pncad::geom_core::Tol;

    /// The verdict bits a plate's assertion lands on: its nominal `f64`
    /// verdict, and the Monte Carlo lane's verdict tally and its
    /// population of the asserted web. The sizes are the shop's and not
    /// ε's, so ε moves only which samples the lane leaves unevaluated: at
    /// 1e-6 the escalation band is 0.01 mm wide and holds some, and the
    /// default row and the least one share a pin. The rows are named by
    /// `test_utils::eps_row`.
    const PINNED: [(&[&str], &str); 2] = [
        (
            &["1e-6"],
            "real: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=501 violated=6 unevaluated=5 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
cut: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=501 violated=6 unevaluated=5 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512",
        ),
        (
            &["1e-9", "least"],
            "real: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=499 violated=13 unevaluated=0 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
cut: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=499 violated=13 unevaluated=0 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512",
        ),
    ];

    /// The jig study's bits, at every ε: no sample falls under its floor.
    const JIG: &str = "jig: nominal Holds Holds { measured: 4558673246493684320, bound: 4558212077891841583 }; mc holds=512 violated=0 unevaluated=0 web 3f43a3525565a412 3eefa2a87a2e7f99 3f4239c42c409da0 3f45392e4c9bf554 512";

    fn verdict_bits(name: &str, p: &Plate, tol: Tol) -> String {
        let ev = evaluate::<f64>(
            &p.doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        )
        .expect("nothing stops the run");
        let nominal = match ev.value(p.assertion).map(|v| &v.payload) {
            Some(ValuePayload::Assertion(v)) => {
                format!("{} {:?}", v.label(), v.clone().map(f64::to_bits))
            }
            other => panic!("{name}: the assertion has a verdict, got {other:?}"),
        };
        let analyzed = analyzed_box(&p.doc, &AnalysisPolicy::default());
        let mc = monte_carlo(
            &p.doc,
            &analyzed,
            &McConfig::default(),
            &pncad::document::Stop::default(),
            tol,
        )
        .expect("the Monte-Carlo lane answers");
        let tally = mc
            .assertions
            .iter()
            .find(|a| a.node == p.assertion)
            .expect("the assertion has a row");
        let web = {
            let v = mc
                .values
                .iter()
                .find(|v| v.var == p.web)
                .expect("the web has a row");
            (v.mean, v.sigma, v.min, v.max, v.measured)
        };
        format!(
            "{name}: nominal {nominal}; mc holds={} violated={} unevaluated={} web \
             {:016x} {:016x} {:016x} {:016x} {}",
            tally.holds,
            tally.violated,
            tally.unevaluated,
            web.0.to_bits(),
            web.1.to_bits(),
            web.2.to_bits(),
            web.3.to_bits(),
            web.4
        )
    }

    /// **The plate's verdicts hold their bits** (INTENT stage 2 test 13):
    /// the web is a definition over the distance measure, and its nominal
    /// and sampled verdicts are pinned for the shop study, for the plate with
    /// its holes cut, and for the jig study ([`PINNED`], [`JIG`]). What each
    /// certified leaf of the jig study answers is held to the web's own
    /// sums, in `demo-tour certified`.
    #[test]
    fn the_plate_verdicts_hold_their_bits() {
        let tol = Tol::witness();
        let lines = [
            verdict_bits("real", &demo_tour::plate::real_study(tol), tol),
            verdict_bits(
                "cut",
                &demo_tour::plate::cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol),
                tol,
            ),
        ]
        .join("\n");
        let jig = verdict_bits("jig", &jig_study(tol), tol);
        println!("{lines}\n{jig}");
        let eps = tol.eps();
        let row = test_utils::eps_row(eps);
        let Some((_, pinned)) = PINNED.iter().find(|(at, _)| at.contains(&row.as_str())) else {
            panic!(
                "no plate verdicts are pinned at eps={eps}: run this row with --nocapture \
                 and add the printed lines as that ε's pin"
            );
        };
        assert_eq!(lines, *pinned, "a plate verdict moved at eps={eps}");
        assert_eq!(jig, JIG, "a verdict of the jig study moved at eps={eps}");
    }

    /// **The cut plate evaluates over its whole study box, no node
    /// refusing.** The tour's plate with its holes subtracted, evaluated
    /// over the whole study box at `Sym<Interval>`: the blank, both hole
    /// extrudes, their placed copies and both `Subtract`s build. The
    /// circle verb stores the radius it gated, the door turns the bores'
    /// and rims' frames onto the recorded radial, the readers of a point
    /// against a radius read the rationalized gap, and the volume
    /// reading's premises are walked at the scalar that built the body.
    ///
    /// Red under each of: the circle verb storing `radius.abs()`
    /// (`profile::path::circle_loop`), which refuses the hole's own
    /// extrude at `geom_brep::CertifyRead::MappedSource`; and the door's arc
    /// arm turned onto the start vertex's normalized offset in place of
    /// the recorded radial (`sweep::swept::sketch_direction`), which
    /// refuses the same extrude at `geom_brep::CertifyRead::EndpointStart`.
    #[test]
    fn the_cut_plate_evaluates_over_its_study_box_with_no_node_refusing() {
        use demo_tour::plate::cut_plate;
        use pncad::analysis::{ParamBox, SymbolicDials};
        use pncad::document::{Evaluation, Node, NodeStanding};
        use pncad::geom_core::{Interval, Sym};
        let tol = Tol::witness();
        let p = cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol);
        let analyzed = analyzed_box(&p.doc, &AnalysisPolicy::default());
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(ParamBox::of(&analyzed))),
            ..EvalOptions::default()
        };
        let dials = SymbolicDials::default();
        let (refused, subtracts) = pncad::geom_core::sym::with_session_retry(
            dials.budget(),
            dials.rules,
            dials.retry,
            || {
                let ev: Evaluation<Sym<Interval>> =
                    evaluate(&p.doc, None, &CancelToken::new(), &opts, tol)
                        .expect("nothing stops the run");
                let refused: Vec<String> = ev
                    .order
                    .iter()
                    .filter_map(|id| match ev.usable(*id) {
                        Err(NodeStanding::Failed { .. }) => ev
                            .node_error(*id)
                            .map(|e| format!("node {id:?}: {:?}", e.kind)),
                        _ => None,
                    })
                    .collect();
                let subtracts = ev
                    .order
                    .iter()
                    .filter(|id| {
                        matches!(p.doc.node(**id), Some(Node::Subtract { .. }))
                            && ev.usable(**id).is_ok()
                    })
                    .count();
                (refused, subtracts)
            },
        )
        .0;
        assert!(refused.is_empty(), "no node refuses: {refused:#?}");
        assert_eq!(subtracts, 2, "both holes are cut");
    }
}
