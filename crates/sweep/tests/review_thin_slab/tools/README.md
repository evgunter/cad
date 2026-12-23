# Reviewer tooling for PR 10095 (frozen head 7ca918c52f)

Run from a worktree of this branch; the scripts name the reviewer's
scratch paths and need those edited first.

- `run.sh <label> [filters]` builds the `review_thin_slab` test target and
  runs it, 4 threads, output to `out/<label>.txt`. `CAD_TOLERANCE_EPS`
  picks the row.
- `mutant.py <name>` edits `crates/topo/src` in place: `box` and `nopart`
  (the author's two), `oneend`, `curved`, `noerr`, `above`, `x1001`,
  `boxlong` (the box reading with 40 000 cuts and no stall) and `trace`
  (no mutant: prints each gap `part_gap` returns). `mut.sh` applies one,
  runs, and reverts.
- `summ.py` tallies a run; `cmp.py a b` lists every ask whose verdict
  differs between two runs.
- `gapcheck.py out/trace.txt` checks each traced gap against the distance
  from the piece's segment to the slab's face met with the cell, in
  closed form (run `PROBE_GAP=1 mut.sh trace trace probe::slab_f64_extruded_turned`).
