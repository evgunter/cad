//! **Where an edge of one solid crosses an edge of another at a curved wall,
//! the crossing that the two edges read stands.**
//!
//! A block has a round trough along z, and a void inside whose ridge touches the
//! trough's bottom from below at the origin: one solid, that touches itself
//! there. A wedge in the trough and a bar in the void share nothing with the
//! block. No reading puts a round wall beside flat ones between two solids, and a
//! touch left unread for a curved wall would be held on its record, with an
//! overlap as well.
//!
//! *Not yet*
//! (`work/censusread/a-round-wall-over-a-ridge-leaves-a-sound-pair-a-crossing.md`):
//! the two are sound.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{prism_on, sketch_at, sketch_from_axes};
use topo::{AtRestBody, Body, Cell, Cited, Cites, Contact, ContactRecords, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

fn finished(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol()).unwrap()
}

/// Over an (x, y) outline, from `-half` to `half` in z; each corner has the
/// bulge of the side after it.
fn up(outline: &[(f64, f64, f64)], half: f64) -> AtRestBody<f64> {
    let outline = (outline.iter())
        .map(|&(x, y, b)| (Point2::new(x, y), b))
        .collect();
    finished(prism_on(sketch_at(-half), outline, 2.0 * half, tol()))
}

/// Over a (y, z) triangle with its tip at the origin, from `-long` to `long`
/// in x.
fn across(deep: f64, half: f64, long: f64) -> AtRestBody<f64> {
    let from = Point3::new(-long, 0.0, 0.0);
    let plane = sketch_from_axes(from, Vec3::unit_y(), Vec3::unit_z(), tol());
    let outline = [(0.0, 0.0), (-deep, half), (-deep, -half)];
    let outline = outline.map(|(y, z)| (Point2::new(y, z), 0.0)).to_vec();
    finished(prism_on(plane, outline, 2.0 * long, tol()))
}

/// The block and `tool` in one body, the block first or last.
fn beside(tool: &AtRestBody<f64>, first: bool) -> Body<f64> {
    let trough = [
        (-2.0, -3.0, 0.0),
        (2.0, -3.0, 0.0),
        (2.0, 1.0, 0.0),
        (1.0, 1.0, -1.0),
        (-1.0, 1.0, 0.0),
        (-2.0, 1.0, 0.0),
    ];
    let trough = up(&trough, 2.0);
    let solid = trough.solids().next().unwrap().0;
    let void = across(1.0, 0.5, 1.5);
    let block = topo::test_support::grafted_reverted_unrefused(&trough, solid, &void);
    let block = topo::finish(topo::Built::of(block), tol()).unwrap();
    let mut both = topo::Assembled::<f64>::new();
    let pair = if first {
        [&block, tool]
    } else {
        [tool, &block]
    };
    for body in pair {
        both.graft_finished(body, None, tol()).unwrap();
    }
    Body::clone(both.body())
}

/// The cells said to interfere, with `records` held.
fn interfering(body: &Body<f64>, records: &ContactRecords) -> Vec<[Cell; 2]> {
    let found = topo::validate_pseudomanifold(body, records, tol()).unwrap_err();
    let pair = |e: &ValidationError| match e {
        ValidationError::TouchInterference { a, b, .. } => Some([*a, *b]),
        _ => None,
    };
    found.iter().filter_map(pair).collect()
}

/// The wedge's edge crosses the void's ridge under the trough. Red, with nothing
/// said to interfere, where the curved wall's cause replaces the crossing.
#[test]
fn a_wedge_in_a_round_trough_keeps_its_crossing() {
    let wedge = up(&[(0.0, 0.0, 0.0), (0.2, 0.8, 0.0), (-0.2, 0.8, 0.0)], 1.0);
    for first in [true, false] {
        let found = interfering(&beside(&wedge, first), &ContactRecords::default());
        assert!(
            matches!(found[..], [[Cell::Edge(_), Cell::Edge(_)]]),
            "{found:?}"
        );
    }
    panic!("TROUGH measured");
}

/// The bar's ridge touches the trough's round face inside both, from the side
/// that the void is on. With that touch on record the two cells are read, and by
/// themselves they cross.
#[test]
fn a_bar_under_a_round_trough_crosses_it_on_record() {
    for first in [true, false] {
        let both = beside(&across(0.8, 0.2, 1.0), first);
        let round =
            |f: &topo::FaceKey| matches!(both.face_surface(*f), Ok(geom::Surface::Cylinder { .. }));
        let trough = both.faces().map(|(f, _)| f).find(round).unwrap();
        let ridge = |e: &topo::EdgeKey| {
            let (a, b) = both.edge_vertices(*e).unwrap();
            let ends = [a, b].map(|v| topo::readback::vertex_point(&both, v).unwrap());
            // The bar ends at 1, and the void at 1.5.
            (ends.iter()).all(|p| p.y.abs() + p.z.abs() < 1e-12 && p.x.abs() < 1.2)
        };
        let ridge = both.edges().map(|(e, _)| e).find(ridge).unwrap();
        let touch = Contact::new(&both, Cell::Edge(ridge), Cell::Face(trough)).unwrap();
        let record = ContactRecords::from_iter([Cited::new(touch, Cites::decided(0))]);
        let gate = topo::finish(topo::Built::of(both.clone()).recording(record.clone()), tol());
        eprintln!("TROUGH gate {:?}", gate.map(|b| format!("{:?}", b.bar())).map_err(|e| e.as_slice().to_vec()));
        let found = interfering(&both, &record);
        assert!(
            (found.iter())
                .any(|c| c.contains(&Cell::Edge(ridge)) && c.contains(&Cell::Face(trough))),
            "{found:?}"
        );
    }
    panic!("TROUGH measured");
}
