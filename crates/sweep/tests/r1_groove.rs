//! Review probe: a cut that divides a face of a recorded seat into the seat
//! and a piece that only touches the other face's outline.
use crate::common::arc_seats::{Outline, prism};
use geom_core::Tol;
use topo::{Assembled, BooleanOp, BooleanResult, Built, SweepStrategy};
fn tol() -> Tol { Tol::witness() }
const Q: f64 = core::f64::consts::SQRT_2 - 1.0;
fn case(what: &str, a: Outline, b: Outline, cutter: Outline, z0: f64, h: f64) {
    let mut both = prism::<f64>(a, 0.0, 1.0);
    topo::graft_disjoint_all_keyed(&mut both, &prism(b, 1.0, 1.0)).unwrap();
    let two = topo::finish_assembled(Assembled::of_solids(both), tol()).unwrap();
    println!("G {what}: seat rows {} findings {}", two.body.records().rows().len(), two.findings.len());
    let tool = topo::finish(Built::of(prism::<f64>(cutter, z0, h)), tol()).unwrap();
    match topo::boolean_op_with(BooleanOp::Subtract, &two.body, &tool, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => println!("G {what}: BUILT solids {} rows {} volume {:?}", out.body.solids().count(), out.body.records().rows().len(), topo::mass_properties(&out.body, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume).ok()),
        Ok(BooleanResult::Empty) => println!("G {what}: EMPTY"),
        Err(e) => println!("G {what}: REFUSED {:?}: {e}", e.kind()),
    }
}
#[test]
fn grooves() {
    let bar_a: Outline = &[(0.0, 0.0, 0.0), (10.0, 0.0, 1.0), (10.0, 1.0, 0.0), (0.0, 1.0, 0.0)];
    let bar_b: Outline = &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 9.0, 1.0), (0.0, 9.0, 0.0)];
    let square_a: Outline = &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (10.0, 1.0, 0.0), (0.0, 1.0, 0.0)];
    let square_b: Outline = &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 9.0, 0.0), (0.0, 9.0, 0.0)];
    let groove: Outline = &[(-1.0, 0.5, 0.0), (2.0, 0.5, 0.0), (2.0, 1.0, 0.0), (-1.0, 1.0, 0.0)];
    let inside: Outline = &[(-1.0, 0.25, 0.0), (2.0, 0.25, 0.0), (2.0, 0.75, 0.0), (-1.0, 0.75, 0.0)];
    for (n, a, b) in [("round ends", bar_a, bar_b), ("round lower", bar_a, square_b), ("round upper", square_a, bar_b), ("square", square_a, square_b)] {
        case(&format!("{n}, groove to the seat's edge"), a, b, groove, 1.0, 0.5);
        case(&format!("{n}, groove inside the seat"), a, b, inside, 1.0, 0.5);
    }
    // A plate with one rounded corner, a block standing on it over its straight side.
    let plate: Outline = &[(0.0, 0.0, 0.0), (3.75, 0.0, Q), (4.0, 0.25, 0.0), (4.0, 3.0, 0.0), (0.0, 3.0, 0.0)];
    let block: Outline = &[(1.0, 2.0, 0.0), (2.0, 2.0, 0.0), (2.0, 4.0, 0.0), (1.0, 4.0, 0.0)];
    let slot: Outline = &[(0.5, 2.5, 0.0), (2.5, 2.5, 0.0), (2.5, 3.0, 0.0), (0.5, 3.0, 0.0)];
    case("rounded plate, overhanging block, slot to the plate's side", plate, block, slot, 1.0, 0.25);
}
#[test]
fn bridges() {
    let u: Outline = &[(4.5, -0.5, 0.0), (5.5, -0.5, 0.0), (5.5, 5.5, 0.0), (-0.5, 5.5, 0.0), (-0.5, 4.5, 0.0), (4.5, 4.5, 0.0)];
    let square_a: Outline = &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (10.0, 1.0, 0.0), (0.0, 1.0, 0.0)];
    let square_b: Outline = &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 9.0, 0.0), (0.0, 9.0, 0.0)];
    let mut all = vec![("square bars", square_a, square_b)];
    all.extend(crate::common::arc_seats::SEATS);
    for (what, a, b) in all {
        let two = crate::common::arc_seats::bars::<f64>(a, b).body;
        for z0 in [0.5, 1.0] {
            let bridge = topo::finish(Built::of(prism::<f64>(u, z0, 0.5)), tol()).unwrap();
            for (order, x, y) in [("bridge first", &bridge, &two), ("bars first", &two, &bridge)] {
                let got = topo::boolean_op_with(BooleanOp::Union, x, y, SweepStrategy::Realized, tol());
                println!("G {what}, bridge from {z0}, {order}: {}", match got { Ok(_) => "BUILT".into(), Err(e) => format!("{:?}: {}", e.kind(), e.to_string().chars().take(170).collect::<String>()) });
            }
        }
    }
}
