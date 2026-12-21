//! **The gate's ask over a union's solids, refused at the departure
//! arm past the depth floor**: the check `review_curved`'s and the
//! strut's unions are pinned to, spelled once. Each union's curved
//! cell parts from its partner at the clearance walk's depth floor only
//! along a searched direction (`topo` `clearance.rs`
//! `searched_separation`), and each solid then refuses at the departure
//! arm at a shared edge
//! (`work/embed/a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge.md`).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Band, Tol};
use topo::clearance::{
    Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell,
};
use topo::{BooleanError, BooleanResult};

/// **Each solid of a built union refuses at the departure arm at a
/// shared edge** under the gate's ask (`clearance::embedded` at the
/// default depth and 65,536 pairs), the union holding no record. Panics,
/// naming `what`, if it does not build, holds a record, or any solid
/// reads anything else: a `Budget` refusal is the walk running out of
/// depth again, and any other reading is a moved verdict to re-pin.
#[track_caller]
pub fn each_solid_refuses_departure(
    what: &str,
    built: Result<BooleanResult<f64>, BooleanError>,
    tol: Tol,
) {
    let band = Band::linear(tol).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        max_vertex_alone_depth: topo::clearance::DEFAULT_MAX_VERTEX_ALONE_DEPTH,
    };
    let built = built.unwrap_or_else(|e| panic!("{what} builds: {e:?}"));
    let at = &built
        .body()
        .unwrap_or_else(|| panic!("{what} is not empty"))
        .body;
    assert!(
        at.records().is_empty(),
        "{what} holds no record, so the gate asks it"
    );
    for (solid, _) in at.solids() {
        let faces = at.faces_of_solid(solid).unwrap();
        let verdict = topo::clearance::embedded(&at.geometric(), faces, band, budgets).verdict;
        println!("[verdict-read] {what}: {verdict:?}");
        assert!(
            matches!(
                verdict,
                Embedding::Refused(EngineRefusal::Uncertified {
                    shared: SharedCell::Edge(_),
                    arm: CertificateArm::Departure,
                    ..
                })
            ),
            "{what}: the solid {solid:?} refuses at the departure arm at a shared edge past the \
             depth floor; it now reads {verdict:?}, so re-pin it (embedded, if that is what it \
             reads)"
        );
    }
}
