//! `demo_tour::tolerance`'s tests.

mod tests {
    use demo_tour::plate::{Plate, RADIUS_SIGMA, SPACING_HALF_WIDTH, WEB, WEB_BOUND, plate};
    use demo_tour::tolerance::*;
    use pncad::analysis::{AnalysisPolicy, McConfig, analyzed_box, drive, monte_carlo};
    use pncad::document::{CancelToken, EvalOptions, ValuePayload, evaluate};
    use pncad::geom_core::Tol;

    /// The verdict bits a plate's assertion lands on: its nominal `f64`
    /// verdict, the Monte Carlo lane's verdict tally and its population
    /// of the asserted web, and — at the certifiable box — what the
    /// requirement decides over the certified leaves, with its masses.
    /// The pins, one per ε row CI gates (1e-6, the default 1e-9, the
    /// least, keyed by `test_utils::eps_row`): the studies are built from `tol.eps()`, so their verdict
    /// bits are a function of the row. At 1e-6 the Monte Carlo lane
    /// leaves 24 of the real plate's samples unevaluated, where the
    /// finer rows evaluate all of them. The least row was measured at
    /// 1.37e-12.
    const PINNED: [(&str, &str); 3] = [
        (
            "1e-6",
            "real: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=482 violated=6 unevaluated=24 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
cut: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=482 violated=6 unevaluated=24 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
certifiable: nominal Holds Holds { measured: 4558673246493684320, bound: 4558673090415105098 }; mc holds=512 violated=0 unevaluated=0 web 3f43a929d0544c58 3e33818d12ab46b9 3f43a90e02f5d8a0 3f43a948c8f04d5c 512; leaves HOLDS over every certified leaf holds 3fefd3d2aadd38d5 violated 0000000000000000 unevaluated 0000000000000000",
        ),
        (
            "1e-9",
            "real: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=499 violated=13 unevaluated=0 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
cut: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=499 violated=13 unevaluated=0 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
certifiable: nominal Holds Holds { measured: 4558673246493684320, bound: 4558673246337605741 }; mc holds=512 violated=0 unevaluated=0 web 3f43a92a303c9eb1 3d93f96572a381d8 3f43a92a291e92cc 3f43a92a382a5808 512; leaves HOLDS over every certified leaf holds 3fefd3d2aadd38d5 violated 0000000000000000 unevaluated 0000000000000000",
        ),
        (
            "least",
            "real: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=499 violated=13 unevaluated=0 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
cut: nominal Holds Holds { measured: 4558673246493684320, bound: 4557750909289998842 }; mc holds=499 violated=13 unevaluated=0 web 3f438e85babb60ac 3f0e4e721371c0fa 3f3fb4c4f36116c8 3f47f8928a0e25e4 512\n\
certifiable: nominal Holds Holds { measured: 4558673246493684320, bound: 4558673246493470492 }; mc holds=512 violated=0 unevaluated=0 web 3f43a92a305529bb 3cfc057d4095337a 3f43a92a3052aab8 3f43a92a3057f1a0 512; leaves HOLDS over every certified leaf holds 3fefd3d2aadd38d5 violated 0000000000000000 unevaluated 0000000000000000",
        ),
    ];

    fn verdict_bits(name: &str, p: &Plate, leaves: bool, tol: Tol) -> String {
        let ev = evaluate::<f64>(
            &p.doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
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
        let mut line = format!(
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
        );
        if leaves {
            let verdict = drive(
                &p.doc,
                &analyzed,
                &parallel(),
                &pncad::document::Stop::default(),
                tol,
            )
            .expect("the nominal builds");
            let (decided, masses) =
                requirement_over_leaves(&p.doc, &analyzed, &verdict, p.assertion, tol)
                    .expect("the replays run to completion at the default member budget");
            line.push_str(&format!(
                "; leaves {} holds {:016x} violated {:016x} unevaluated {:016x}",
                describe(&decided),
                masses.holds.to_bits(),
                masses.violated.to_bits(),
                masses.unevaluated.to_bits()
            ));
        }
        line
    }

    /// **Half of an eight-leaf drive of the real study certifies.** The
    /// plate's holes are cylinders, and each leaf reads the edges of their
    /// caps, discs whose boundary points all lie on the rim. Red (no leaf,
    /// and minutes a leaf) where a disc is read as running nothing from its
    /// rim: a run of 0 at `f64` and an enclosure of it over the box decide a
    /// rim's class two ways.
    #[test]
    fn half_of_eight_leaves_certify() {
        let tol = Tol::witness();
        if tol.eps() != 1e-9 {
            println!("counted at the default ε alone");
            return;
        }
        let doc = demo_tour::plate::real_study(tol).doc;
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = pncad::analysis::DriveConfig {
            max_leaves: 8,
            ..parallel()
        };
        let stop = pncad::document::Stop::default();
        let read = drive(&doc, &analyzed, &config, &stop, tol).expect("the nominal builds");
        assert_eq!((read.certified().len(), read.refused().len()), (4, 4));
    }

    /// **The plate's verdicts are the bits they were before a measure
    /// became one primitive** (INTENT stage 2 test 13): the web is a
    /// definition over the distance measure now, and every verdict
    /// over it — nominal, Monte Carlo and per leaf — lands where the
    /// measure's own arithmetic landed. Each ε row has its own pin
    /// ([`PINNED`]).
    #[test]
    fn the_plate_verdicts_hold_their_bits() {
        let tol = Tol::witness();
        let spread = tol.eps() / 64.0;
        let (half, sigma) = (0.05 * spread, 0.2 * spread);
        let worst = 2.0 * half + 2.0 * (3.0 * sigma);
        let rss3 = 3.0 * ((2.0 * half / 3.0_f64.sqrt()).powi(2) + 2.0 * sigma.powi(2)).sqrt();
        let lines = [
            verdict_bits("real", &demo_tour::plate::real_study(tol), false, tol),
            verdict_bits(
                "cut",
                &demo_tour::plate::cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol),
                false,
                tol,
            ),
            verdict_bits(
                "certifiable",
                &plate(half, sigma, WEB - 0.5 * (worst + rss3), tol),
                true,
                tol,
            ),
        ]
        .join("\n");
        println!("{lines}");
        let eps = tol.eps();
        let row = test_utils::eps_row(eps);
        let Some((_, pinned)) = PINNED.iter().find(|(at, _)| *at == row) else {
            panic!(
                "no plate verdicts are pinned at eps={eps}: run this row with --nocapture \
                 and add the printed lines as that ε's pin"
            );
        };
        assert_eq!(lines, *pinned, "a plate verdict moved at eps={eps}");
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
                    evaluate(&p.doc, None, &CancelToken::new(), &opts, tol);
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
