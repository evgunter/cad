//! Review probe: each fault, against the unit's three name rows. A test that fails is a fault no row sees.
#![allow(clippy::all, clippy::pedantic, clippy::panic, clippy::print_stdout, unsafe_code, unused)]
use crate::lib_g17_shell_node as rows;
fn against(mutant: &str) {
    unsafe { std::env::set_var("R3_MUT", mutant) };
    let all: [(&str, fn()); 3] = [("cut in two", rows::a_rim_that_an_edit_cuts_in_two_loses_its_name), ("pocket out", rows::a_pocket_broken_out_keeps_its_walls_end_apart_from_the_rim), ("risen wall", rows::an_opening_beside_a_risen_wall_names_each_of_its_rims_faces)];
    let red: Vec<&str> = all.iter().filter(|(_, f)| std::panic::catch_unwind(*f).is_err()).map(|r| r.0).collect();
    println!("R3MUT {mutant}: red {} {red:?}", red.len());
    assert!((mutant == "none") == red.is_empty(), "R3MUT {mutant}: red {red:?}");
}
#[test]
fn none() {
    against("none");
}
#[test]
fn n_never_alone() {
    against("n_never_alone");
}
#[test]
fn n_always_alone() {
    against("n_always_alone");
}
#[test]
fn n_kinds() {
    against("n_kinds");
}
#[test]
fn n_enters() {
    against("n_enters");
}
#[test]
fn n_no_hollow() {
    against("n_no_hollow");
}
#[test]
fn n_no_own() {
    against("n_no_own");
}
#[test]
fn n_tie() {
    against("n_tie");
}
#[test]
fn cross_names() {
    against("cross_names");
}
#[test]
fn enters() {
    against("enters");
}
#[test]
fn sense() {
    against("sense");
}
#[test]
fn order() {
    against("order");
}
#[test]
fn twin_any() {
    against("twin_any");
}
#[test]
fn no_mixed() {
    against("no_mixed");
}
#[test]
fn any_hole() {
    against("any_hole");
}
#[test]
fn round_any() {
    against("round_any");
}
#[test]
fn skip_ring_outer() {
    against("skip_ring_outer");
}
