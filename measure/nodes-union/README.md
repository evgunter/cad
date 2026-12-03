# MEASUREMENT ONLY — the cross's union at Interval, mirrored, since past-corner

Harness (this branch only): `TMP_NOWALK=1` restores main's pre-8075 conic
floor for ellipses (`arc_distance_floor` reads the cover alone);
`TMP_NODES=1` prints every cross-face pair decision (`TMPN`) and every
refusal; `TMP_READON=1` reads the injectivity walk on past refusals;
`self_intersection_proves_injectivity::tmp_nodes_union` runs the ∪'s legs
(`TMP_LEG` filters, e.g. `"on the grid, mirrored Interval"`).

Files: `legs-*.txt` (first exits, after = main, before = TMP_NOWALK),
`readon-*.txt` (every refusal, read on), `*.pair.gz` (3v1 × 10v5's walk
decisions on the on-grid mirrored Interval leg), `edges.txt` (the leg's
edges, faces either side, end points in the mirrored frame),
`geo.py`/`oracle.py` (the cylinder chart, w = axis × u_ref, checked against
the Outside placements: `python3 oracle.py <TMP_NODES log>`).

## The cone cut beside the wrap (`BASE_CUT_BESIDE_THE_WRAP`)

`tmp_cone_beside_wrap` (`TMP_PSI`, `TMP_LEG`) runs its eight legs;
`TMPARM` (in `injective::departure`, under `TMP_NODES`) names the arm
each certificate took. `cone-legs-*.txt`: first exits after/before;
`cone-*.pair.gz`: wall 3v1 × base 6v1's decisions, as built at f64;
`cone_oracle.py`: the as-built faces, analytic, against the Outside
placements.
