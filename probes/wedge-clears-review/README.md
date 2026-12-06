# Reviewer probes for PR 8359 (`embed/wedge-clears` @ `82b76ba8de`)

Never merged. Probe rows:

- `crates/topo/src/tongue_rows/rows.rs` (below "Reviewer probes"), each at
  `f64` and `Interval`, three poses:
  - `probe_a_face_through_its_neighbour_past_their_edge_is_never_embedded`:
    `B` passes through `A` along the line of their shared edge, past its end.
  - `probe_a_far_corner_back_within_the_band_is_never_embedded`: `B`'s far
    corner stands 0.5ε to 50ε over `A`'s inside.
  - `probe_the_tongue_between_and_beyond_its_pinned_settings`: `the_tongue`
    at `h` 0.05 to 5 bands, `y0` 1e-2 to 1e-4, `xt` 1 to 3 (slow: 5 min).
  - `probe_a_plane_wedge_is_embedded_only_past_the_band`: a bare wedge
    (most settings do not build: the fixture's edge description escalates).
- `crates/topo/tests/contact9_side_codes.rs`:
  `probe_the_sector_sliver_from_inside_the_band_to_past_it`.

Run: `cargo nextest run --profile ci --ignore-default-filter -p topo -E 'test(/probe_/)' --no-capture`.

Mutants: `python3 probes/wedge-clears-review/mutants.py <name>` applies one
to the tree (`M2 M4 M5 M6 M7a M7b M8 M9`; `M1` and `M3` are in the report);
`run-mutant.sh` is the row set each was run against.
