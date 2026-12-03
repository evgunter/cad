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

## Method of the wall-set counts

`TMP_STRICT` prints one `TMPSTRICT` line each time `present_line_corner`
reaches its wall check with a wall beside (`site=line_corner`) or
`beside_line` reaches its wall checks (`site=beside_line`), with both rules'
verdicts. A count is the number of such lines on stderr of one
`embed_walk` run. The first pass's 58 and 6 are
`walk-after.tmpstrict` (50 + 8 line-corner lines, 6 beside-line lines).

## Fix pass (head `1b112a1c4b`, main `c9cc651d9` merged)

`beside_line` now asks `S`'s own placed line, past its near bound, over the
hull of `R` and the cell, whatever the zero. Records under `fix/`.

| measure | before (`TMP_RELAXED`) | after |
|---|---|---|
| tour walk | 82 of 85; `bench`, `bench60`, `bench90` `Crosses (1v1, 8v1)` | byte-identical |
| census door, `topo --test all` `ci` (1112 rows, 4607 solids) | 4424 E, 147 C, 36 R | identical, row by row |
| reads the strict rule refuses, the relaxed one read | — | walk 0; census 0; `topo --lib` 30, all in this PR's rows |

Wall sets on the walk: 55 at the line corner (47 read, 8 refused under both
rules) and 3 at `beside_line` (all read), from `fix/walk-*.tmpstrict`; the
first pass's 58 and 6 changed with main's merge (`cutaway_above` and
`cutaway_below` split differently, the same before and after). The census
run prints no `TMPSTRICT` line: no body row in it reaches either site with a
wall beside. That is a measurement, not a guard: nothing pins it, and a
body row that reaches the sites later is not announced.
