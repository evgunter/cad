Probes of the review of PR 11024 (never merged). The rows are in
`crates/profile/src/review_pair_probe.rs`, all `#[ignore]`d:

- `box_against_members`: boxes against 25 members each, with loops of two,
  near-full and concentric arcs, segments a few bands long. No parting.
- `two_short_lines_on_one_line`: the box reads the overlap along one line, a
  member along the other. Parts on `Overlap` and `Touch`.
- `dump_f64`: one byte a pair, to compare two builds (`cmp.py`, `truth.py`).
- `a_cap_beside_the_gap`: `arc_clear_of_carrier` on a crossing, by radius.
- `a_hole_through_a_far_centred_arc`: the same at a whole table profile.
- `a_refusal_called_final_in_its_words_and_not_on_the_record`.
- `time_of_validation`.

`mut.py` holds the mutants. `CAD_TOLERANCE_EPS`, `PROBE_SEED`, `PROBE_N`,
`PROBE_SECS`, `PROBE_FAR` and `PROBE_BIG` steer them.
