---
id: a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued
kind: issue
title: A cell past a vertex whose corner is the face's extreme on the column axis reads the alone curve (and a wall) continued past it; record a stop at V by the corner-extreme rule, not by the box's provenance
status: closed
closed: 2026-12-06
pr: 8377
opened: 2026-12-05
priority: P2
cost: M
---


## Finding

Traced by `embedchart/curve-ulp-past-v` (2026-12-05) on the tie bar
(`germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`,
the donut against the bar `x = 0.0053`, `w = 0.277`). That unit
records a stop at the vertex `V` for a curve read alone through a
corner where `graph_read`'s columns end exactly at `V`'s own chart
reading (`Graph::stops`). One of the three refusals then leaves the
`graph_run` past-V exit (for `graph_of:unsigned`). The other two
still exit there, at the cell
`u = (-0.2770000000000007, -0.2748359375000007)` on the plane face:
`V`'s reading is `u ∈ (-0.277, -0.2769999999999996)`, so the cell's
column end lies 7e-16 past it. That end is the plane face's own chart
box (the bar's side `y = -w`, rounded outward), not a cell that
reaches past `V` into the face: in exact arithmetic no point of the
face lies past `V` on `u` there. The plane curve's parameters run 4
ulps past `V`'s (`-1.3915898976917602` against `-1.3915898976917611`).

## The question

Whether the strip between `V`'s reading and that box bound may be
bridged as `Along::ending` bridges a side's stop: as two readings of
one vertex (the box is the hull of the face's boundary readings, `V`
the extreme one), or only where the column end is the curve's own
reading of `V`, as now. The first certifies more. Its soundness
needs that no face point lies in the strip, which the box alone does
not certify, because it is rounded outward from the same readings. Two
defensible answers that change what is certified: reported, not
decided.

## Design (2026-12-05, two designers, converged)

The answer does not come from box provenance. Ending at the face's box says nothing about the strip. B found 86 fat-bar ends at REFLEX corners where a provenance-plus-few_ulps bridge drops real face points.

The answer is the **corner-extreme stop**. Its spec, conditions (a)–(d) with (d) read over the widened R, is in the "## Design revised" section of `a-run-turning-square-at-its-vertex-is-signed-by-no-separator`.

It lands as its own unit in `graph_read` and `present_wall`. It also answers `a-zero-read-alone-through-a-corner-on-a-wall-or-chart-line-records-no-stop-at-the-vertex` for walls, and it closes the same (d) gap in PR 8348's exact-reading rule. On its own it changes no verdict.

Probes: embedchart/design-face-box-B @ 9aa889b0e (TMP_FB, TMP_FBV).

## Closed (2026-12-06, PR 8377)

The corner-extreme stop is in `stops_at_vertex` and `corner_extreme`, and is shared by `graph_read` and `present_wall`. Under (a), O is placed against V's reading as well as its direction (review B MAJOR-1): O's carrier ends read within vc when along, and nowhere past vc on the strip side when leaving. Off a plane it uses `Iso::at`. (d) also gates PR 8348's exact rule.

No verdict moves: fat bar 185/80, tie bar 7/3 (past-v 2 → 0). With square-to-both t on top, the fat bar reaches 191/74, but the tie bar stays at 7/3. Every tie-bar stop the bound withdraws has O stored exactly on the column at ±0.277, while the curve's own reading of V misses it by 1–4 ulps. These are two readings of one vertex, and neither encloses the other. The trace is in `measure/embedchart-corner-extreme-stop.md` on `embedchart/corner-extreme-stop-measure` @ 7be033ce9.

- Strip side (225 decisions, O 1 or 3 ulps past vc): bridging needs the joint concession, which the design excludes. They stay refused.
- Far side (126 decisions, O 4 ulps beyond vc, away from the strip): reading (d) over the hull of vc and O's reading may bridge them with no tolerance. This is carried to the square-to-both unit as a separable part.
