//! **The gate's ask over a union's solids**, spelled once: each embedded, as
//! `review_curved`'s unions and the strut's are pinned. Each union's curved cell
//! parts from its partner at the clearance walk's depth floor only along a
//! searched direction (`topo` `clearance.rs` `searched_separation`), and the
//! walk goes on past it to the edge that the two share.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Band, Tol};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use topo::{BooleanError, BooleanResult};

/// **Each solid of a built union is embedded** under the gate's ask
/// (`clearance::embedded` at the default depth and 65,536 pairs), the
/// union holding no record and at least one solid. Panics, naming
/// `what`, if it does not build, holds a record or no solid, or any
/// solid reads anything else.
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
/// printed (`[verdict-read]`). Panics, naming `what`, if the union does
/// not build, holds a record, or holds no solid.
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
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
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
    let read: Vec<_> = at
        .solids()
        .map(|(solid, _)| {
            let faces = at.faces_of_solid(solid).unwrap();
            let verdict = topo::clearance::embedded(&at.geometric(), faces, band, budgets).verdict;
            println!("[verdict-read] {what}: {verdict:?}");
            (solid, verdict)
        })
        .collect();
    assert!(
        !read.is_empty(),
        "{what} holds a solid, so the gate asks one"
    );
    read
}
