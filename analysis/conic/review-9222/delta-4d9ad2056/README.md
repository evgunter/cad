# Delta read of PR 9222 at frozen head 4d9ad2056 (first review: 79e62f7fc36)

- `probes/geom_review_9222_delta.rs`: `Nearest::Every`'s clearance against
  264 sampled members of each box (1,512 boxes, two frames, centres to 1e9),
  and `Azimuth::is_undirected` / `near` / `principal_in` on underflowing
  directions.
- `probes/geom_brep_review_9222_diff.rs`: the first review's differential
  with an `EveryPoint` arm; `out/diff-head2.cases` is this head, to set
  against `../out/diff-main.cases` and `../out/diff-head.cases`.
- `scripts/mutant2.py`, `scripts/run-mutants2.sh`, `out/run-mutants2.log`:
  X1, X9, N5, U1, L1 (geom), T1 to T3, E1, E2, E4 (geom-brep), S1 (sweep),
  E3 (step-import). The scripts ran in the head checkout itself.

Wire a probe as the parent README says.
