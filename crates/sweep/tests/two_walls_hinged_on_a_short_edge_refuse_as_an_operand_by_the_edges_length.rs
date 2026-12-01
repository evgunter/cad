//! **Two walls a hundred long, hinged on the edge they share, are
//! refused as a boolean operand where that edge is short** — today's
//! outcome, pinned, not its merit
//! (`work/splitdoor/the-operand-gate-reads-two-faces-one-plane-over-the-edge-they-share.md`).
//!
//! A profile `(0,0) (100,δ) (200,0) (200,50) (0,50)` with `δ = k·ε·50`,
//! extruded: the two walls under the mid-side vertex are each 100 long,
//! turn `k·ε` about the vertical edge they share, and stand `100·k·ε`
//! apart at their far ends. The finish keeps them two faces, and the
//! face-pair door, read over the ball of both, reads every pair of the
//! body's faces apart. The body is united with a brick 100 away, so only
//! the operand gates run.
//!
//! The operand gate (`reduce::gate_maximal_faces`) reads "these two
//! faces are one plane" over the ball of the shared EDGE. Extruded 1
//! high, the edge is 1 long: the turn times it is `k·ε`, a Zero for
//! `|k| < 1`, and the gate refuses the body as two faces a producing op
//! should have merged (`NonMaximalFaces`). No door can repair it: there
//! is nothing to merge. Extruded 100 high the same walls pass. Whether
//! the body is an operand turns on how tall it was extruded, not on its
//! faces.
//!
//! A gate that reads the pair over the two faces turns the 1-high rows
//! red; they are then the answer.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::boolean::{PairVerdict, carrier_pair_decided};

/// The hinged slab, its walls turned `k·ε` about their shared edge,
/// extruded `height` high.
fn hinged_walls(k: f64, height: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let eps = Band::linear(tol).unwrap().zero();
    let delta = k * eps * 50.0;
    let pts = [
        (0.0, 0.0),
        (100.0, delta),
        (200.0, 0.0),
        (200.0, 50.0),
        (0.0, 50.0),
    ];
    let lp = bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect());
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let body = sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: height,
            side: sweep::ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    sweep::test_support::finished("the hinged slab", body, tol)
}

#[test]
fn two_walls_hinged_on_a_short_edge_refuse_as_an_operand_by_the_edges_length() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let far = sweep::test_support::finished(
        "the far brick",
        sweep::test_support::brick::<f64>((300.0, 301.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    for k in [0.5, -0.5, 0.9] {
        for (height, refused) in [(1.0, true), (100.0, false)] {
            let label = format!("walls turned {k}·ε, extruded {height} high");
            let slab = hinged_walls(k, height, tol);
            let faces: Vec<_> = slab.faces().map(|(key, _)| key).collect();
            assert_eq!(faces.len(), 7, "{label}: the walls are two faces");
            for (i, &f) in faces.iter().enumerate() {
                for &g in &faces[i + 1..] {
                    let door = carrier_pair_decided(&slab, f, &slab, g, band);
                    assert!(
                        matches!(door, Ok(Ok(PairVerdict::Apart(_) | PairVerdict::TwoKinds))),
                        "{label}: the face-pair door reads {f:?} and {g:?} apart: {door:?}"
                    );
                }
            }
            let union = topo::union(&slab, &far, tol);
            if refused {
                assert!(
                    matches!(
                        union,
                        Err(topo::BooleanError::NonMaximalFaces {
                            operand: topo::Operand::A,
                            ..
                        })
                    ),
                    "{label}: the operand gate reads the walls one plane over their edge: {:?}",
                    union.map(|_| ())
                );
            } else {
                assert!(
                    union.is_ok(),
                    "{label}: the union answers: {:?}",
                    union.map(|_| ())
                );
            }
        }
    }
}
