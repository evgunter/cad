---
id: a-run-turning-square-at-its-vertex-is-signed-by-no-separator
kind: issue
title: A torus run that turns about a right angle at its vertex (a spiric wall and the parallel it meets reflex) is presented, and signed by no separator: graph_run's next edge does not advance along the shared spiric's tangent
status: open
opened: 2026-12-02
priority: P1
cost: M
---


## Finding

Found by `embedchart/torus-wall-corner`. A torus face's reflex corner
of a spiric wall and a parallel is now presented as one run: the wall
up to the vertex `V` and the parallel on from it, a graph over `u`
(`present_corner`'s `Reading::Wall` fallback and `run_from_line`).
Its zero is the run, past `V` along the parallel (`RunOn`). Only the
graph separator signs such a zero (`sign_on`'s `Zero::Curve` arm),
under a graph run on along that edge (`graph_of`, `graph_run`).

**The graph refuses every one of them, at `graph_run`.** On the
measure branch (`embedchart/torus-wall-corner-measure`, `TMP_GATE` +
the presentation probe `TMP_CVP`/`TMP_CVS`, which presents the plane's
side, + `TMP_TWC`), `germ_torus_doors::a_chord_across_the_hole_is_pierced_not_passed`
reaches `graph_of` with the torus run 16 times. All 16 return `None`
at `graph_run`: the parallel's advance along `t`, the shared spiric's
tangent at the piece's middle, is not decided positive over its
reached piece. The spiric runs mostly along the tube's meridian
direction (its wall image is a graph over `v`). The parallel runs
along the ring. They meet nearly square in space, so the parallel
does not advance along `t` at all, and `γ` past `V` is no graph over
`s`. Every reflex witness of the row ends the same way under the
probe: `budget/d40-44 split:unparted Plane:Of(Curve) x Torus:Of(Curve(run))`
(the donuts 28; `a_nearest_tie…` 3, the two `lift_probes` rows 2
each, `a_ring_stored…` 14, `a_torus_wall_holding…` 8; the chord's one
refusal ends on the torus's column typing instead,
`a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local`).

**No separator present signs it.** The cap's plane (the carrier arm)
holds the spiric continued past `V`, and at a reflex corner that runs
into the torus face. The face crosses the plane there, so no carrier
separator parts it, and `sign_on` reads no run under a carrier anyway.
A plane through `V` (`planes_through`) holds neither the spiric nor
the parallel. What would sign it is a separator whose zero set follows
the run: a graph over a direction both edges advance along away from
the turn (the bisector of the two tangents at `V`, not `t`), or two
graphs joined at `V`. That is a separator design: whether `graph_of`
takes the direction it is a graph over from the run rather than from
the shared edge changes what the graph arm certifies.

Couples: EMBEDCORNER's `graph_of` work (PR 8036's `graph_run` change),
and `curved-presentation-reads-plane-and-cylinder-images-only` (shape
S), without which the plane is not presented and no pair reaches
`graph_of`.

## 2026-12-05: the fat corner bar's wedges end here too

`embedchart/torus-wedge` reads a torus corner of two wall images that
leave the vertex on one side of its `v` column (a wedge) over `u`, as
one run (`Reading::Wedge`, `curve_onward` on two wall images). On the
fat corner bar (`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`,
census door on `embedchart/torus-wedge-measure`, dev opt-level 1), 160 of
the 184 asks that refused at the wedge now hold. The other 24 present
the wedge run against a presented plane and refuse at the depth floor
with every piece pair unparted: `graph_of` returns `None` at
`graph_run` (stamped `graph_of:graph_run`). The other wall image, along
which the run goes on past `V`, does not advance along the shared
spiric's tangent there: two spirics of two square planes meet about
square on the torus, the shape above with a wall image in the
parallel's place.


## 2026-12-05: design pair dispatched (EMBEDCHART)

Two Opus designers (`briefs/design-square-run.md` on `embedchart/briefs`)
are weighing a separator for a run that turns square at V. The options:
(G), a graph over a direction both edges advance along (the bisector);
(J), two graphs joined at V; or another reading.

## Design (2026-12-05, square-run design pair, converged)

Measured on embedchart/design-square-run-A (switch TMP_UX), fat corner bar, 265 asks. Main is 185 embedded / 80.
- U (the curve zero clamp, row `a-curve-zero-on-its-own-edge-runs-an-ulp-past-the-vertex-so-the-graph-refuses-it`) alone moves nothing: 185 / 80.
- U plus `t` square to both faces' leaving directions: 191 / 74.
- U plus a candidate list of `t`s: the identical 6 asks, so the list adds no ask. Drop it.
- Tie bar `a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name`: 7/3 becomes 10/0 (both designers measured this).

U's rule is that a side zero, or a curve zero with `past.is_none()`, is read within its edge's span at any width, and a `past`-read zero is never trimmed. The overrun is 1.3e-14 to 3.9e-14, so a tolerance will not do.

The fix for this row, landed after U:
1. `graph_of`, at a run, takes `t` square to both faces' leaving directions, oriented along the shared edge. Neither face's rate then depends on the slope. It falls back to the shared edge's tangent where that direction gives nothing, so existing certificates keep their direction.
2. A doc correction: `t` is a choice, not a premise, since every premise is re-checked for any `t`.

Both designers drop slope by abscissa: under square-to-both it only narrows |∇ψ|. The 12 asks left at `graph_run` (the sharp notch) go to `a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation`.
