# design-rpe-A probe (MEASUREMENT ONLY, never merged)

Tree: `6186177aa` + the census door (`TMP_GATE`, ported to the current
`embedded` signature) + the probe: a row not defined past its span is
read at a corner up to its vertex only (`Through::stops`): its run may
end at the vertex instead of passing the columns' far end; read alone
only where the other edge does not advance past the vertex's column
and is decided onto the face side (the columns stop at the vertex),
else as one run on along the other edge (`line_onward`), as today.
`TMPRPE` prints each such corner's column axis, `leaving`'s decision
and whether the other edge stays on the curve's side of the column.

Dev profile, opt-level 1, f64, each test alone.

| witness | PR 8050 E/R, refusing pair | probe E/R, refusing pair |
|---|---|---|
| sf2b wedge | 12/4, cap 6v1 × cone 9v1 (corner, depth 8) | 12/4, outer cone 1v1 × cavity cone 9v1, `Budget(Depth 40)` |
| shell7 frustum | 2/3, 6v1 × 9v1 (depth 6) | 2/3, 1v1 × 9v1, `Budget(Depth 40)` |

The cone's corner (hyperbola × rim) is read over `v`, the rim on the
vertex's column (`back=true`): the columns stop at the vertex. No verdict
reads `Crosses`.
