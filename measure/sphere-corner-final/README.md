# MEASUREMENT ONLY — sphere-corner, final head `15f88d5d53` against its merge base `01a293b5d5`

Census door (`TMP_GATE`, `validate`/`assembled` doors, budgets depth default, 65 536 pairs) on
reviewer A's 462 `sweep::all` tests (456 exist), dev opt-level 1, nextest 4 threads, 300 s cap.
Base = this tree with `crates/topo/src/injective.rs` from `01a293b5d5`.

- head: 429 pass, 5 fail, 22 time out; base: 429 pass, 6 fail, 21 time out (the lune row and
  `a_trimmed_face_cut_beside_its_pole_builds` swap places at the cap).
- Crosses: 14 asks at both, the same tests.
- Moved, outside the capped tests, Refused → Embedded only:
  `a_pierce_ring_beside_a_sphere_island_stays_outside` (7), `a_hemisphere_base_and_a_brick_bottom_are_cut_alike_in_either_order` (4),
  `torax_axial::torax_the_sphere_lune_lifts_its_rims_onto_the_caps` (1). `snowman::a_bar_through_a_ball...` is Embedded at both.
- Capped tests differ by truncation only. `sphere_face_flips` draws its seed per run; re-run alone at
  `CAD_FUZZ_SEED=0x2c1033c3fda9b095`: 108 asks, identical (`f-*.txt`). That seed fails the test's own
  assertion at both (filed: `work/green/a-sphere-face-flip-at-one-seed-is-refused-by-tier-3-and-measured-by-the-door.md`).

Tour walk (`demos/tour`, `cargo run --release --example embed_walk`, ε 1e-9): base and head identical,
every line and receipt (`w-*.txt`): WALK TOTAL 82 of 85 hold, the three bench `Crosses`.
