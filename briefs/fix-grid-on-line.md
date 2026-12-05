# EMBEDCHART — the walk's grid lands on the face's stored lines (implementer brief)

Unit row: `work/embedchart/a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line.md`
(P1). Read the whole row; the section "Redesigned under the one-sided
touch" is the design and supersedes the "Design" section above it. It
also closes
`work/embedchart/a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side.md`.

- **Branch**: `embedchart/grid-on-line`, from main `1dc615c7b96f21d8dc48354cd226f9dc0aab1e40`
  (the orchestrator's row edits land on main shortly; merge main).
- **Review tier: dual.** It changes how the walk splits cells and places
  its window, which every chart presentation reads.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The design (two designers converged in two rounds; build it)

Probe branches, for measurement only (take the ideas and the harness,
not the code):
- `origin/embedchart/design-gridline-B` @ `2f37a6100`. Switches:
  `PROBE_GAP` (W), `PROBE_LINES=1 PROBE_CORNERS=1` (K),
  `PROBE_FACESIDE`, `PROBE_ANCHOR` (rejected), `PROBE_PRINT`. The
  census door is `TMP_GATE` with the `ce_mini` target.
- `origin/embedchart/design-gridline-A-probe` @ `a2edd14dc`.

1. **K, the corner cut.** It goes in `clearance`'s split, and is the
   walk's own decision.
   - When a chart cell holds one of its face's chart corners strictly
     inside (past the touch on both axes), cut the cell on **one** axis,
     at that corner's stored line, instead of halving it.
   - A chart corner is a vertex where two coordinate-line edges on
     different axes meet, read off the face's boundary (`iso_of` /
     the lift's rows).
   - The cut value is the line's bound on the face's side. At `f64`
     that is the stored value. On a turn-shifted copy, where the line
     is an enclosure about an ulp wide, it is the bound on the face's
     side.
   - Never cut both of V's lines, and never cut at every stored line:
     either puts V at a cell corner, which is the opposite-quadrant row.
   - Fall back to halving where the cut does not strictly split the
     cell.
   - Decide which axis is cut, and say why. B's probe cut self-pairs
     too (`split_self`) and counted convex corners as well. Say whether
     to keep that, with measurements.
2. **W, the whole-turn window.** It goes in `PeriodicChartWindow`.
   - A periodic channel whose window spans a whole turn gets no slack.
   - The window is one turn, starting in the middle of the widest gap
     between the face's stored lines on that channel.
   - Argue that it still holds every point of the face (one turn plus
     an ulp).
3. **`on_cell_side` is unchanged.** Do not build the outward-bound
   reading; it belongs to the `Interval` row.
4. **No new concession**; the count stays seven. Update the module docs
   that describe the split and the window.

## Witnesses (f64 unless noted; counts are B's probe, census door is ce_mini)

| witness | main | expected |
|---|---|---|
| `a_reflex_corner_on_a_cells_side::the_bar_on_the_meridian_plane_at_f64` | 10/20 | 2/20 (mirrored only, the filed mirrored row) |
| bar, census door | 12/26 | 0/26 |
| box edge, census door | 24/78 | 8/78 (trace the residue; the few-ulps-short row?) |
| vertex on the box face, body rows (incl. mirrored) | 2/20 | 0/20 |
| coaxial seam π/4 | 0/10 | 0/10 |
| coaxial seam swept 0.7 / 0.9 (pinned refusing on main) | 4/4 | 0/4, re-pin to embedded |
| the same at `Interval` | 4/4 | 4/4, unchanged (the `Interval` row) |

Also required:
- the tour walk, identical;
- topo's `clearance` and `injective` units;
- the full kernel suite.

W re-grids **every** whole-turn face, so look for verdicts that moved
anywhere. Nothing may move from `Crosses` or a pinned refusal to
`Embedded` without a trace.

## Mutants (each a row that goes red)

| mutant | red on |
|---|---|
| K off (halve) | 0.7 / 0.9 seam |
| K on both axes, or on every line | π/4 seam |
| W keeps its slack | bar |
| W anchored at the hull's low end | vertex on the face |
| cut at V's enclosure mid, or at the line's outward bound | bar at the turn-shifted copy of u = 0 |

## Fence and couplings

- `clearance.rs` is EMBEDWALK's, with no active lane. Add a dated
  "Note from EMBEDCHART" to `work/embedwalk/log.md`.
- Live on this track:
  - `embedchart/torus-wedge`: `injective.rs` `reading` and
    `curve_onward`;
  - `embedchart/endpoint-census`: a census note.

  No overlap is expected; merge main as things land.
- Not part of this unit:
  - the opposite-quadrant row (now P1, its own unit);
  - the `Interval` row;
  - the mirrored bar.
- On landing:
  - close the grid-rounding row;
  - re-pin D's witness;
  - re-pin the bar and vertex-on-face `f64` rows to embedded where
    they move.

## Done

The common brief's "What must hold" and "Report", plus before and after
on every witness above, each mutant red, and the box-edge residue traced
or filed.
