# Review probes for PR 10838 at `6b71a57559` (never merged)

- `door_by_pose.rs`: a `sweep` test module (add it to `crates/sweep/tests/all.rs`). One line a pose:
  the door in both orders and the union. `ZZ_N`, `ZZ_PART` pick the draws, `ZZ_UNION=1` runs the
  union, `ZZ_ONLY=108,114` runs every op at those poses. Run on the head and on `3e71880f33`.
- `compare.py`: compares the two runs' outputs.
- `rim_wedge_probes.rs`: unit probes, appended to `rim_wedge.rs`.
- `mutants.patch`: mutants of `rim_wedge.rs`, picked at run time by `ZM=n`.

Junction on main and refused on the head, at eps 1e-9: `ZZ_PART=0 ZZ_N=360`, poses 108, 114, 127,
253, 295. No op builds on main at any of the 42 such poses.

`a_touch_rests_on_no_first_cut` red with no mutant: `CAD_FUZZ_SEED=32`, `65`, `113`.

`zz_rev_off_only` in `door_by_pose.rs` draws rims off radially and along the axis only. `ZM=20` in
`mutants.patch` is no mutant: it is the cure asked about, each cut compared at the rim's nearest
point, in `Places::over` and in `Touch::holds`.

Replay at the fix pass, `2b7fc47ad6`: `zz_places.patch` gives `zz_unit` its door (`door_by_pose.rs`
needs it, or drop that test). `compare_fix.py` compares it with main and the old head.
`ZZ_BOWL=1` draws a bowl in the rod's mouth, which must never read `Junction`.
