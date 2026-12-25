//! REVIEW probe (PR 11167, never merged): the unit rows beside `rehome`.
#![allow(missing_docs)]
use topo::boolean::review_fate_rows::owed_rows as o;
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for (name, row) in [
        ("goes_with_the_chords_it_is_owed", o::a_lone_vertex_on_the_new_pieces_edge_goes_with_the_chords_it_is_owed as fn()),
        ("two_sides_is_no_one_pieces", o::a_lone_vertex_whose_chords_leave_on_two_sides_is_no_one_pieces),
        ("goes_with_its_own_edge", o::a_ring_with_its_vertices_on_the_new_pieces_edge_goes_with_its_own_edge),
        ("no_chord_places_refuses", o::a_lone_vertex_no_chord_places_refuses),
    ] {
        println!("{name}: {}", if std::panic::catch_unwind(row).is_ok() { "ok" } else { "RED" });
    }
}
