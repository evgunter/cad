Review of PR 10719 at cf1145b9a0 against b704cee45c. Never merged.

- `crates/geom-brep/tests/probe_line_plane.rs`: the draws, also run on the merge
  base. `PROBE_N` draws a cell, `PROBE_OUT` a directory for one code a draw.
  Rows to look at: `one_end_in_the_gap_and_the_other_leaving_it`,
  `families_driven`, `a_turning_line_off_at_its_middle`, `a_terminal_stall`.
- `mutants-by-env.patch`: one build, the mutant picked by `MUT`.
