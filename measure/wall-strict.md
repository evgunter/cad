# EMBEDCORNER wall-strict — measurement (never merged)

Tree: `embedcorner/wall-strict` plus the census door (`TMP_GATE`, the
clearance/validate hunks of `a915824f6`) and `TMP_STRICT`, which logs the
strict and the relaxed wall read side by side at `present_line_corner` and
`beside_line`. `TMP_RELAXED` makes both sites act on main's relaxed read:
the before, in the same build.

| measure | before | after |
|---|---|---|
| tour walk (`embed_walk`, release) | 82 of 85; `bench`, `bench60`, `bench90` `Crosses (1v1, 8v1)` | byte-identical |
| census door, `topo --test all`, `ci` profile (1112 rows, 4607 solids) | 4424 E, 147 C, 36 R | identical, row by row |
| reads the strict rule refuses and the relaxed one read | — | walk 0; census 0; `topo --lib` (3717) 3, all in this PR's new rows |

On the walk the line corner reads 58 wall sets and `beside_line` 6; every
one agrees under both rules. No body row in the census run reaches either
site with a wall beside.
