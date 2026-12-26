# Fix pass: `embedcorner/line-arc-tangent`, PR 11495

Terms: `briefs/fix-common-1226.md`. Reports to read, both: `review/line-arc-tangent-1.md` on
`origin/embedcorner/review-line-arc-tangent-1` (commit `6ffaae7723`) and `review/line-arc-tangent-2.md` on
`origin/embedcorner/review-line-arc-tangent-2` (commit `af66593ce2`). Reviewed head `94e68ad5b3`. Below, "R1" and
"R2" are those two reports.

TAKEN:
- **R1 MINOR-1 (a refusal at a quadrant corner is not final, and depends on edge order).** The `Zero::Point` arm
  reads only the side the edge lies on, as `tied_flat` does; rows pin both edge orders and the mirrored pose.
- **R2 MINOR-1 (`Cross` can fire on a valid horn).** Where the edge's own face has a horn at the vertex (its corner
  there holds the edge and an edge tied to it), `crossed_by` raises no `Cross` from the first-order direction alone:
  keep no fact there (the reading is main's) unless you can decide it soundly at second order; a row pins it.
- **R2 MINOR-2**: rows that red each of the three bound terms the report names (the overhang behind c's line, ψ(c),
  H_aa over the hull rather than at the vertex): use a sphere and a torus, and a vertex off the carrier.
- **R2 MINOR-3**: a row that reads a kept `IntoCorner` off a built body (validate's producer wired end to end), so
  unwiring the producer reds it; make the torus test's `rest.all(crossed)` fail on an empty `rest`.
- **R2 MINOR-4**: with a kept fact, a piece the reader cannot read returns None (later arms run as on main), not
  `Split`; a plane F is excluded from the arm. A row pins a pair a later arm certifies with a fact kept.
- **R1 MINOR-3**: keep the `tied` guard (m4) and add the reviewer's row (a short side tied to a long bound) that reds
  without it; the PR body says what it guards.
- **R1 MINOR-4**: a row that pins the inflection ruling's 20 asks at `Embedded` by pair (slow set is fine).
- **R1 MINOR-5**: rows for `into_corner_apart` and `side_of` themselves.
- **NOTEs**: fix the `departure` doc's arm order; one sentence in claim 7 on `Cross` against a nonzero in-band rise.

NOT YOURS (the orchestrator files it for Ev): the Zero bend (R1 MINOR-2, R2's NOTE). Leave the behaviour as it is,
keeping no fact and refusing nothing, which is main's reading; say in the PR body that the question is filed.
