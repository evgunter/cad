//! Second review's probe (PR 7931): the operand gate's one-plane reading
//! of two faces across an edge is levered at the EDGE's reach
//! (`reduce::gate_maximal_faces`), not at the faces'. Two walls 100 long
//! hinged on a shared edge 1 long. Prints; asserts nothing.

use geom_core::{Band, Tol};

use super::{Operand, PairVerdict, carrier_pair_decided};

#[test]
fn review2_two_walls_hinged_on_a_short_edge_at_the_operand_gate() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    println!("PROBE gate eps={eps:e} K={}", band.escalate() / eps);
    for k in [0.0, 0.05, 0.5, -0.5, 0.9, 5.0, -5.0, 50.0, 5000.0] {
        // The walls' planes turn `theta` about the shared edge.
        let theta = k * eps;
        let delta = theta * 100.0 / 2.0;
        let profile = [
            (0.0, 0.0),
            (100.0, delta),
            (200.0, 0.0),
            (200.0, 50.0),
            (0.0, 50.0),
        ];
        let built = std::panic::catch_unwind(|| {
            crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol).body
        });
        let Ok(body) = built else {
            println!("PROBE gate k={k}: the prism fixture panics");
            continue;
        };
        let raw_gate = super::reduce::gate_maximal_faces(&body, Operand::A, band);
        let gate_txt: String = format!("{raw_gate:?}").chars().take(90).collect();
        // The door's verdict on every pair of plane faces across an edge
        // that the gate refuses, or that reads other than apart.
        let mut pairs = Vec::new();
        for view in body.edge_views() {
            let sides = crate::readback::edge_sides_of(&body, view.key(), view.record());
            let (f1, f2) = sides.faces();
            let door = carrier_pair_decided(&body, f1, &body, f2, band);
            let kind = match &door {
                Ok(Ok(PairVerdict::One { verdict, .. })) => format!("ONE(aligned={})", verdict.aligned()),
                Ok(Ok(PairVerdict::Apart(d))) => {
                    if matches!(raw_gate, Err(super::BooleanError::NonMaximalFaces { edge, .. }) if edge == view.key()) {
                        format!("APART({:?})", d.margin)
                    } else {
                        continue;
                    }
                }
                other => format!("{other:?}").chars().take(60).collect(),
            };
            pairs.push(kind);
        }
        let fin = <f64 as crate::AtRestPolicy>::finish(crate::Built::of(body), tol);
        let fin_txt = match &fin {
            Ok(_) => "finished".to_string(),
            Err(e) => format!("NOT FINISHED {e:?}").chars().take(160).collect(),
        };
        let op = fin.ok().map(|slab| {
            let far = crate::test_support::finished(
                "the far brick",
                crate::test_support_fixtures::brick::<f64>((300.0, 301.0), (0.0, 1.0), (0.0, 1.0), tol),
                tol,
            );
            let u: String = match crate::union(&slab, &far, tol) {
                Ok(_) => "union answers".into(),
                Err(e) => format!("union: {e:?}").chars().take(110).collect(),
            };
            u
        });
        println!("PROBE gate k={k} (walls part by {}·eps at their far ends): gate={gate_txt} | door on the gate's pair / non-apart pairs: {pairs:?} | {fin_txt} | {op:?}", k * 100.0);
    }
}
