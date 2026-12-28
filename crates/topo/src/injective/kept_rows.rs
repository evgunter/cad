//! Rows of the kept presentations ([`super::KeptCells`]). **Every one a
//! walk of this crate's unit tests takes from its store is held against the
//! same one presented afresh** ([`hold`]), so each row here and elsewhere
//! in them that asks a body's embedding question holds what the stores key
//! on. The crate's integration tests (`tests/`) and other crates' compile
//! topo without it.
#![allow(clippy::expect_used)]

use super::super::Presentation;
use super::Unpresented;
use std::cell::Cell;

/// What the stores of this thread gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    /// Presented, for no store held it.
    pub(crate) fresh: usize,
    /// Taken from a store.
    pub(crate) kept: usize,
    /// Dropped, for the level did not read it.
    pub(crate) dropped: usize,
}

thread_local! {
    static TALLY: Cell<Tally> = const { Cell::new(Tally { fresh: 0, kept: 0, dropped: 0 }) };
    /// Whether [`hold`] compares.
    static HOLDS: Cell<bool> = const { Cell::new(true) };
}

/// `run` with nothing presented for the comparison's sake ([`hold`]): for a
/// row that counts the work a question does.
pub(crate) fn uncompared<R>(run: impl FnOnce() -> R) -> R {
    let held = HOLDS.replace(false);
    let ran = run();
    HOLDS.set(held);
    ran
}

/// What `run` answers, and what the stores gave while it ran.
pub(crate) fn taken_by<R>(run: impl FnOnce() -> R) -> (R, Tally) {
    let before = TALLY.replace(Tally::default());
    let ran = run();
    (ran, TALLY.replace(before))
}

/// A store presented a cell.
pub(super) fn presented() {
    let t = TALLY.get();
    TALLY.set(Tally {
        fresh: t.fresh + 1,
        ..t
    });
}

/// A store dropped `n` that its last level did not read.
pub(super) fn dropped(n: usize) {
    let t = TALLY.get();
    TALLY.set(Tally {
        dropped: t.dropped + n,
        ..t
    });
}

/// A store gave `got`: it is what `afresh` presents, in every part
/// ([`words`]).
pub(super) fn hold<'h>(
    got: &Result<Presentation<'h>, Unpresented>,
    afresh: impl FnOnce() -> Result<Presentation<'h>, Unpresented>,
) {
    let t = TALLY.get();
    TALLY.set(Tally {
        kept: t.kept + 1,
        ..t
    });
    if HOLDS.get() {
        assert_eq!(words(got), words(&afresh()), "a kept presentation");
    }
}

/// Every part of a presentation: its form, and each piece's surface (the
/// very one it borrows, the face's or a pose's), map, rectangle, zero,
/// corner and origin. The readings its cache holds are functions of these.
pub(in super::super) fn words(of: &Result<Presentation<'_>, Unpresented>) -> String {
    let read = match of {
        Err(why) => return format!("{why:?}"),
        Ok(read) => read,
    };
    let form = match read {
        Presentation::Vacuous => "vacuous",
        Presentation::Of(_) => "one",
        Presentation::Pair(..) => "pair",
        Presentation::Sectors(_) => "sectors",
    };
    let pieces: Vec<String> = read
        .pieces()
        .into_iter()
        .map(|p| {
            format!(
                "{:p} {:?} {:?} {:?} {:?} {} {:?}",
                p.surface, p.map, p.x, p.y, p.zero, p.corner, p.origin
            )
        })
        .collect();
    format!("{form} {pieces:?}")
}

/// **A question presents a cell once for the pairs that read it again**: of
/// what the certificates of the revolved notch's cone face and one step's wall
/// read, which split some forty times, its stores give more than a third. Red where the walk's
/// certificates are not handed the stores, a store drops what the last level
/// read, or the walk never tells its stores that a level is done.
#[test]
fn a_question_presents_a_cell_once_for_the_pairs_that_read_it_again() {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    use crate::revolved_notch_bodies::at_f64::rows::{POSES, clear, the_revolved_notch};
    let tol = geom_core::Tol::witness();
    let built = the_revolved_notch(clear(), POSES[0]);
    let of = crate::geometric(&built.body, tol).expect("tier 3 passes");
    let faces = ["S", "stepR"].map(|name| built.faces[name]).to_vec();
    let band = geom_core::Band::linear(tol).expect("the witness band");
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let (report, tally) = taken_by(|| embedded(&of, faces, band, budgets));
    assert_eq!(report.verdict, Embedding::Embedded);
    assert!(3 * tally.kept > tally.fresh + tally.kept, "{tally:?}");
    assert!(2 * tally.dropped > tally.fresh, "{tally:?}");
}
