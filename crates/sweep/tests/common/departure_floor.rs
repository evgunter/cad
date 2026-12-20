//! **The gate's ask over a union's solids**, spelled once: refused at
//! the departure arm past the depth floor, the check `review_curved`'s
//! unions are pinned to, or embedded, the strut's. Each union's curved
//! cell parts from its partner at the clearance walk's depth floor only
//! along a searched direction (`topo` `clearance.rs`
//! `searched_separation`); `review_curved`'s solids then refuse at the
//! departure arm at a shared edge, and the strut's are embedded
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
    for (solid, verdict) in verdicts(what, built, tol) {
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

/// **Each solid of a built union is embedded** under the gate's ask
/// (`clearance::embedded` at the default depth and 65,536 pairs), the
/// union holding no record. Panics, naming `what`, if it does not build,
/// holds a record, or any solid reads anything else.
#[track_caller]
pub fn each_solid_is_embedded(
    what: &str,
    built: Result<BooleanResult<f64>, BooleanError>,
    tol: Tol,
) {
    for (solid, verdict) in verdicts(what, built, tol) {
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{what}: the solid {solid:?} is embedded; it reads {verdict:?}"
        );
    }
}

/// The gate's ask over each solid of a built union, each verdict
/// printed (`[verdict-read]`).
#[track_caller]
fn verdicts(
    what: &str,
    built: Result<BooleanResult<f64>, BooleanError>,
    tol: Tol,
) -> Vec<(topo::SolidKey, Embedding)> {
    let band = Band::linear(tol).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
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
    at.solids()
        .map(|(solid, _)| {
            let faces = at.faces_of_solid(solid).unwrap();
            let verdict = topo::clearance::embedded(&at.geometric(), faces, band, budgets).verdict;
            println!("[verdict-read] {what}: {verdict:?}");
            (solid, verdict)
        })
        .collect()
}
