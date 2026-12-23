//! Rows of the kept presentations ([`super::KeptCells`]). **Every one a
//! walk of this crate's tests takes from its store is held against the
//! same one presented afresh** ([`hold`]), so each row here and elsewhere
//! that asks a body's embedding question holds what the stores key on.
#![allow(clippy::expect_used, clippy::panic)]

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
}

thread_local! {
    static TALLY: Cell<Tally> = const { Cell::new(Tally { fresh: 0, kept: 0 }) };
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
    assert_eq!(words(got), words(&afresh()), "a kept presentation");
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

/// Probe.
#[test]
fn probe() {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
    let tol = geom_core::Tol::witness();
    let ask = |what: String, body: &crate::Body<f64>| {
        let of = match crate::geometric(body, tol) {
            Ok(of) => of,
            Err(e) => {
                return eprintln!(
                    "{what}: tier 3 {}",
                    format!("{e:?}").chars().take(200).collect::<String>()
                );
            }
        };
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        let faces = body.faces().map(|(k, _)| k).collect();
        let band = geom_core::Band::linear(tol).expect("band");
        let at = std::time::Instant::now();
        let (r, t) = taken_by(|| embedded(&of, faces, band, budgets));
        eprintln!(
            "{what}: {t:?} {:?} {:?} {:?}",
            at.elapsed(),
            r.verdict,
            r.receipt
        );
    };
    for p in 0..2 {
        for w in [0.1, 0.01, 1e-3] {
            ask(
                format!("notch {w} {p}"),
                &crate::revolved_notch_bodies::at_f64::rows::the_revolved_notch(
                    w,
                    crate::revolved_notch_bodies::at_f64::rows::POSES[p],
                )
                .body,
            );
        }
    }
    for w in [0.0, 0.5] {
        ask(
            format!("tongue {w}"),
            &crate::tongue_rows::at_f64::rows::the_tongue(0.01, 0.1, w, 1.0).body,
        );
    }
    ask("dome".into(), &crate::test_support_fixtures::domed_cube().0);
    ask(
        "cube".into(),
        &crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
    );
    ask(
        "quad".into(),
        &crate::test_support_fixtures::quad_prism(
            &[(0.0, 0.0), (3.0, 0.0), (3.1, 0.1), (0.0, 1.0)],
            0.2,
            tol,
        ),
    );
}
