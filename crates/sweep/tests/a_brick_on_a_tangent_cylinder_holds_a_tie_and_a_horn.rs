//! **A brick joined to a cylinder tangent to its wall: the tie is read,
//! the horn beside it is not** (`embed/contact-depth`).
//!
//! The brick `(0, 2) × (0, 2) × (0, 1)` joined to a cylinder of radius 1
//! about `(0, 1)`, `z ∈ [−1, 0]`, tangent to the brick's `y = 0` wall along
//! the `z` line through the origin. The wall (above `z = 0`) and the
//! cylinder (below) share the origin alone, the wall's foot and the
//! cylinder's rim leaving it along `+x`: tier 3's tie, which the
//! certificate reads by its two readings beside the contact
//! (`injective::tied_parted`): the slopes' difference at the vertex, a
//! depth decided within ε, and the bends' sign. Beside it the brick's floor
//! keeps a horn, its two edges leaving the origin along one ray, which no
//! reading of this unit's reads: the body refuses there
//! (`work/embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner.md`,
//! its 2026-12-07 evidence).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell};

use crate::band_open_mixed_chain::door_in_every_pose;

fn tol() -> Tol {
    Tol::witness()
}

fn body() -> topo::AtRestBody<f64> {
    let brick = sweep::test_support::finished(
        "a brick",
        sweep::test_support::brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let can = sweep::test_support::finished(
        "a cylinder",
        sweep::test_support::cylinder_of_arcs_at(4, 1.0, Point2::new(0.0, 1.0), -1.0, 1.0, tol()),
        tol(),
    );
    match topo::union(&brick, &can, tol()) {
        Ok(topo::BooleanResult::Body(bb)) => bb.body,
        other => panic!("the union builds: {other:?}"),
    }
}

/// The face named `name` (its key's `Debug`, stable under the poses'
/// moves): the keys this row's measurement read.
fn named(b: &topo::AtRestBody<f64>, name: &str) -> topo::FaceKey {
    b.faces()
        .map(|(k, _)| k)
        .find(|k| format!("{k:?}") == name)
        .unwrap_or_else(|| panic!("a face {name}"))
}

/// **The tie pair is read and parted; the body refuses at the horn**, in
/// every pose: the wall (3v1, its foot 1v1) and the cylinder (12v1, its
/// rim 16v1), asked alone, are embedded; the whole body refuses
/// `Uncertified` `Departure` at the origin (11v1), naming the floor's
/// horn's face 6v1 against 8v1, never the tie's pair. Red if the tie's
/// readings stop parting its pair, or the refusal moves: a reading of the
/// horn turns the whole body `Embedded`, which re-states this row.
#[test]
fn the_tie_pair_is_parted_and_the_body_refuses_at_its_horn() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    for (pose, report) in door_in_every_pose(body()) {
        let Embedding::Refused(EngineRefusal::Uncertified {
            a,
            b,
            shared: SharedCell::Vertex(v),
            arm,
        }) = report.verdict
        else {
            panic!("{pose}: refused at the horn: {:?}", report.verdict);
        };
        assert_eq!(
            (
                format!("{a:?}"),
                format!("{b:?}"),
                format!("{v:?}"),
                arm.name()
            ),
            (
                "FaceKey(6v1)".to_owned(),
                "FaceKey(8v1)".to_owned(),
                "VertexKey(11v1)".to_owned(),
                "departure"
            ),
            "{pose}: the horn's pair at the origin"
        );
    }
    let b = body();
    let pair = vec![named(&b, "FaceKey(3v1)"), named(&b, "FaceKey(12v1)")];
    let got = topo::clearance::embedded(&b.geometric(), pair, band, budgets).verdict;
    assert!(
        matches!(got, Embedding::Embedded),
        "the tie's pair, the wall and the cylinder: {got:?}"
    );
}
