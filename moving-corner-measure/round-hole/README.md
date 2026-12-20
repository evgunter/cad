# The order-zero switch, restricted (round-hole asks 11 and 17)

From `embed/round-hole-notch-measure` @ `f4ef9708fc`, `round-hole-measure/instrument5.patch`
applied, plus `instrument-s.patch` (the whole diff against `f4ef9708fc`'s tree; it
includes instrument5). Run: `rh-run.sh` (editor-core
`witness_premises_rows::scratch_notch_leaves`, `--include-ignored`, `CAD_GATE_LOG`,
`CAD_LEAVES`). Gate `test` env, ε 1e-9.

Tags: each `Linear` ψ carries the arm of `planes_through` that built it (`about`:
the shared edge's line plane, `q = line_of`; `vertex`: the vertex-alone arm,
`q` the stored vertex; `twoline`). A plane corner carries the edge its chart point
`o` was read off (`two_edges`' `e1`) and that edge's carrier at its end, `L_e`.
`pres=listed` where that edge is one the separator lists, `other-edge` where not,
`curve/other` where the corner is no `two_edges` corner. `CAD_OZ_MODE`:
- `S1`: zero where the arm is `about` and `pres=listed`;
- `S2`: zero where the arm is `about`;
- `S3`: zero where the arm is `vertex`;
- `S23`: either.
`CAD_ORDER_ZERO` is instrument4's switch (every held `Zero::Point`).

Results: see the report section in `../README.md`.
