# The second review's probes for the carry (PR 11174 at `95e154aa3` and `e76a6aa50`)

Not built by the workspace. `rv8_chain.rs` goes in `crates/topo/src/boolean/` as
a module of `reduce.rs`, `rv8_touch.rs` in `crates/topo/src/census/` as a module
of `census.rs`. `CAD_TOLERANCE_EPS` is the `ε`.

- `rv8_chain`: the stepped plate of `emit_union_borders` and its members, joined
  in every order (every `RV_EVERY`th of the five-member scene's), sheared so that
  the riser leans at `RV_SINES`. A shear moves no volume, and the volume owed is
  summed by layers. `RV_LESS` cuts the last member away instead.
- `rv8_chain` with `RV_SHORT`: the diamond ends that many ε past the seam. Its
  volume owed still counts the whole diamond.
- `rv9_random`: random scenes of a block, ramps of 1 to 15 degrees flush with a
  side or set back, upright boxes, bars and prisms that touch a ramp by an edge,
  in every order, with the records each result holds and what the whole census
  finds beside them. `RV_LIST` with `RV_ONLY` prints the records.
- `rv8_touch`: an edge with its foot on or beside a side or a corner of a face,
  by sine, against a record that it lies in the face.

`planar_lane_rows::a_record_carried_past_a_leaning_riser_refuses_no_union` on this
branch is red at `95e154aa3` and `e76a6aa50`, and green at `e3f2b0808`, at ε 1e-6, 1e-9 and
1.37e-12.
