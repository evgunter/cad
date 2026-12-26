//! R1 review probes for MATE-8 (issue 1435). Not part of the unit;
//! recorded on the review branch only.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::Tol;
use topo::{Body, FaceKey, ValidationError};

fn overhang_seat() -> (Body<f64>, FaceKey, FaceKey) {
    let seat = common::overhang_seat(Tol::witness());
    (seat.body, seat.post_top, seat.shelf_bottom)
}

fn spike_overhang_seat() -> (Body<f64>, FaceKey, FaceKey) {
    let seat = common::spike_overhang_seat(Tol::witness());
    (seat.body, seat.post_top, seat.shelf_bottom)
}

fn errors(body: &Body<f64>, a: FaceKey, b: FaceKey) -> Vec<ValidationError> {
    let records = topo::ContactRecords::from_iter(vec![topo::Cited::new(
        topo::Contact::new(body, topo::Cell::Face(a), topo::Cell::Face(b)).unwrap(),
        topo::Cites::decided(0),
    )]);
    match topo::validate_pseudomanifold(body, &records, Tol::witness()) {
        Ok(()) => Vec::new(),
        Err(e) => e,
    }
}

/// Prints all four cells of the red-first table without short-circuiting,
/// so the BEFORE state can be read in one run (`--nocapture`).
#[test]
fn r1_the_four_cells_of_the_table() {
    for (name, seat) in [
        ("spike", spike_overhang_seat as fn() -> _),
        ("overhang", overhang_seat as fn() -> _),
    ] {
        let (body, cap, shelf) = seat();
        println!("{name} cap-first : {:?}", errors(&body, cap, shelf));
        println!("{name} shelf-first: {:?}", errors(&body, shelf, cap));
    }
}
