# EMBEDCHART sharp-notch-two-piece: step 1 re-measure (MEASUREMENT ONLY, never merges)

Tree: `origin/main` @ ec97877963 + the census-door harness of
`embedchart/square-run-t-measure` (applied as a diff) + PR 8636's head
`ceebe1a063` (`graphs_part` stamped: `graph_of:none` / `:unsigned`),
then designer A's `PROBE_TORUS` (9df12d3c0, injective.rs only), then
`TMP_NOTCH` prints (`graph_run`'s refused advance, `graphs_part`'s per-graph
signs, `leaves_curve`'s answer at a curve corner). Dev, opt-level 1, the
`sweep` `all` binary, `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`,
`--exact --nocapture --test-threads=1`. An ask's label is the TMPGATE line
that follows its refusals.

| | Embedded / Refused | at the separator |
|---|---|---|
| main | 191 / 74 | 6 `graph_run:advance`+`graph_of:none`, 6 `graph_of:unsigned` |
| main + 8636 | 191 / 74 | 6 `graph_run:advance`+`none`, 6 `graph_run:advance`+`unsigned` |
| main + 8636 + PROBE_TORUS | 223 / 42 | the same 12, plus 6 `P ∪ T` (9v1 against 13v5/14v3) `graph_run:advance`+`none` |

The 12 (identical sets, main and +8636): B5 only, `T ∖ P` and `T ∪ P` on
the fat torus and the one-face torus (vertex at 0, at 1), each as built
and as read. `T ∖ P` (3v1/5v3, 2v1/4v3): every graph refused at
`graph_run:advance`. `T ∪ P` (3v1/7v3, 2v1/6v3): the square graph is built
and leaves the plane unsigned in the last cell; the carrier-direction
graph is refused at `graph_run:advance`.

At every one of the 12 refusing cells `leaves_curve` answers
`Some(Reflex)` (column `U`, `on=Read`, not stopped): the other edge
leaves onto the far side of the shared edge's continuation. Geometry
(B5, `w = 0.1`): the bar's corner `V = (w, w, z_E)` lies on the torus;
the bar's sector of the torus at `V` (between the end square's oval and
the side `x = w`'s wall) is 35.8° in the metric (48° in the chart), so
the torus face outside the bar is a 324° notch, and piece 2 (between
the continuation and the side wall) is 144°.

The other edge's advance along `t` over its reached piece:
square `t` [-0.00092, 0.0119] (undecided, the row's ~0.02);
the carrier's direction [-0.4886, -0.4871] (decided receding).
PROBE_TORUS reads none of the 12.
