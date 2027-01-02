//! A straddling declared face pair through the public tier-3′ doors at
//! `f64` and at `Dual64`, each door's verdict printed as `Debug` and as
//! `Display`: the certified door certifies the declared seat; the
//! `_structural` door, holding no region door at either scalar, refuses
//! the declared pair typed and reports the two crossings it backs as
//! undeclared. `cargo run -p topo --example lane2_e2e`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

use geom_core::{Dual64, Tol};
use topo::{ContactRecords, ValidationError};

fn render(label: &str, r: Result<(), Vec<ValidationError>>) {
    match r {
        Ok(()) => println!("{label}: OK (certified/clean)"),
        Err(es) => {
            println!("{label}: {} error(s)", es.len());
            for e in &es {
                println!("    debug   : {e:?}");
                println!(
                    "    display : {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::AtRest)
                );
            }
        }
    }
}

fn main() {
    let tol = Tol::try_witness().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });

    // --- f64: the straddle seat with its declared patch pair ---
    let seat = topo::test_support::straddle_seat(tol);
    let mut records = ContactRecords::default();
    records.extend([topo::Cited::new(
        topo::Contact::new(
            &seat.body,
            topo::Cell::Face(seat.post_top),
            topo::Cell::Face(seat.shelf_bottom),
        )
        .unwrap(),
        topo::Cites::decided(0),
    )]);

    render(
        "f64 validate_pseudomanifold (declared)",
        topo::validate_pseudomanifold(&seat.body, &records, tol),
    );
    render(
        "f64 validate_pseudomanifold_structural (declared)",
        topo::validate_pseudomanifold_structural(&seat.body, &records, tol),
    );
    render(
        "f64 validate_pseudomanifold_structural (undeclared)",
        topo::validate_pseudomanifold_structural(&seat.body, &ContactRecords::default(), tol),
    );

    // --- Dual64: the same seat rebuilt ---
    let post: topo::test_support::Prism<Dual64> = topo::test_support::prism_z(
        &[(0.30, 0.20), (0.60, 0.20), (0.60, 0.42), (0.30, 0.42)],
        0.0,
        0.5,
        tol,
    );
    let shelf: topo::test_support::Prism<Dual64> = topo::test_support::prism_z(
        &[(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)],
        0.5,
        0.54,
        tol,
    );
    let mut dual = post.body;
    let keys = topo::graft_disjoint_all_keyed(&mut dual, &shelf.body).unwrap();
    let mut drecords = ContactRecords::default();
    drecords.extend([topo::Cited::new(
        topo::Contact::new(
            &dual,
            topo::Cell::Face(post.top_face),
            topo::Cell::Face(keys.face(shelf.bottom_face).unwrap()),
        )
        .unwrap(),
        topo::Cites::decided(0),
    )]);
    render(
        "Dual64 validate_pseudomanifold_structural (declared)",
        topo::validate_pseudomanifold_structural(&dual, &drecords, tol),
    );
}
