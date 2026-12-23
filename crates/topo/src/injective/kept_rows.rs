//! Rows of the kept presentations ([`super::KeptCells`]): each one a walk
//! takes from its store against the same one presented afresh, over whole
//! bodies' embedding questions; and how many of a question's readings are
//! presented at all.
#![allow(clippy::expect_used, clippy::panic)]

use super::super::Presentation;
use super::Unpresented;
use crate::Body;
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use crate::test_support_fixtures as fixtures;
use geom_core::{Band, Tol};
use std::cell::Cell;

/// What the stores of this thread gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Tally {
    /// Presented, for no store held it.
    fresh: usize,
    /// Taken from a store.
    kept: usize,
    /// Taken from a store on a pose of the face, not its stored chart.
    posed: usize,
}

thread_local! {
    static TALLY: Cell<Tally> = const { Cell::new(Tally { fresh: 0, kept: 0, posed: 0 }) };
    /// Whether each one taken from a store is held against a fresh one.
    static HOLDS: Cell<bool> = const { Cell::new(false) };
}

fn count(add: impl FnOnce(&mut Tally)) {
    TALLY.with(|t| {
        let mut tally = t.get();
        add(&mut tally);
        t.set(tally);
    });
}

/// A store presented a cell.
pub(super) fn presented() {
    count(|t| t.fresh += 1);
}

/// A store gave `got`, on a pose of the face where `posed`: it is what
/// `afresh` presents, in every part ([`words`]).
pub(super) fn hold<'h>(
    got: &Result<Presentation<'h>, Unpresented>,
    posed: bool,
    afresh: impl FnOnce() -> Result<Presentation<'h>, Unpresented>,
) {
    count(|t| {
        t.kept += 1;
        t.posed += usize::from(posed);
    });
    if HOLDS.get() {
        assert_eq!(words(got), words(&afresh()), "a kept presentation");
    }
}

/// Every part of a presentation: its form, and each piece's surface (the
/// very one it borrows, a chart or a pose), map, rectangle, zero, corner
/// and origin. The readings its cache holds are functions of these.
fn words(of: &Result<Presentation<'_>, Unpresented>) -> String {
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

/// `body`'s embedding question, and what its stores gave.
fn asked(what: &str, body: &Body<f64>, holds: bool) -> (Embedding, Tally) {
    let tol = Tol::witness();
    let of = crate::geometric(body, tol).unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let faces = body.faces().map(|(k, _)| k).collect();
    let band = Band::linear(tol).expect("the witness band");
    TALLY.set(Tally::default());
    HOLDS.set(holds);
    let verdict = embedded(&of, faces, band, budgets).verdict;
    HOLDS.set(false);
    (verdict, TALLY.get())
}

/// **What a store gives is what presenting the cell gives**, every time a
/// walk takes one: planes, cones, spheres read on their stored charts and in
/// poses, and a spline wall. Red where [`super::Asked`] leaves out a part a
/// presentation reads: without the near edges, the near vertices or either
/// side of the rectangle, one cell is given another reading's.
#[test]
fn a_kept_presentation_is_the_one_presented_afresh() {
    let tol = Tol::witness();
    let tilted = geom::Frame::new(
        geom_core::Point3::origin(),
        geom_core::Vec3::new(0.6, 0.0, 0.8),
        geom_core::Vec3::new(0.8, 0.0, -0.6),
    );
    let bodies = [
        (
            "a cube",
            fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
        ),
        (
            "a spline edge",
            fixtures::two_cubes_on_one_spline_edge(tol).0,
        ),
        ("a cone's cap", fixtures::cone_cap(0.6, 1.0, tol).0),
        (
            "a cone's band",
            fixtures::seamless_cone_band(0.5, 1.0, tol).0,
        ),
        ("a sphere's cap", fixtures::sphere_cap(0.3, tol).0),
        (
            "a tilted cap",
            fixtures::sphere_cap_framed(0.3, tilted, tol).0,
        ),
        ("a domed cube", fixtures::domed_cube().0),
    ];
    for (what, body) in &bodies {
        let (verdict, tally) = asked(what, body, true);
        eprintln!("{what}: {tally:?} {verdict:?}");
    }
}
