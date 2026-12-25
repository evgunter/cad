//! REVIEW ROWS (PR 11155, never merged): `topo::one_side_rows` run.
use topo::{one_side_author_rows as author, one_side_rows as rows};

#[test]
fn hunt_alone() {
    rows::hunt_alone();
}
#[test]
fn hunt_cut_plates() {
    rows::hunt_cut_plates();
}
#[test]
fn hunt_uncut_shells() {
    rows::hunt_uncut_shells();
}
#[test]
fn hunt_result_sort() {
    rows::hunt_result_sort();
}
#[test]
fn author_brick() {
    author::a_brick_beside_a_brick_records_what_every_member_records();
}
#[test]
fn author_section() {
    author::a_section_read_inside_records_what_every_member_records();
}
#[test]
fn on_rests_on_the_point_read() {
    rows::on_rests_on_the_point_read();
}
