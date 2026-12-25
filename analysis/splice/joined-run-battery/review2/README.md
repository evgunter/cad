# The second review's probes for the carry (PR 11174 at `38a672ecf`)

Not built by the workspace. Both go in `crates/topo/src/boolean/` as modules of
`reduce.rs`; `CAD_TOLERANCE_EPS` is the `ε`.

- `rv8_chain`: the stepped plate and its members in every order (every
  `RV_EVERY`th of the five-member scene's), sheared to the sines in `RV_SINES`.
  With `RV_SIDE` the walls lean along the seam too, by so much for each unit
  across it: the touching edge crosses the side at any angle, `20` is 3 degrees.
  Lost at `38a672ecf`, right at `e3f2b0808`: `RV_SIDE=20`, `near`, orders
  `[3, 1, 2, 0]` and `[1, 3, 2, 0]`; and `RV_SIDE=-3` at sines 0.05 and 0.1.
- `rv9_random`: random ordinary scenes in every order. With `RV_THEN` each result
  goes through one more operation with each of seven blocks (made for
  `RV_SEED=1 RV_ONLY=2 RV_N=110`). Its volume owed stops at x = 3.5, short of a
  few ramps that reach 3.6.

`an_edge_that_ends_on_a_faces_corner_leaves_no_record_that_it_lies_there` in
`planar_lane_rows.rs` on this branch is red at `38a672ecf` and green at
`e3f2b0808`, at ε 1e-6, 1e-9 and 1.37e-12.

- `rv10_side_gone`: a ridge that rests on a brick and leaves over its side, then a
  second brick flush with the first, which takes the side away.
