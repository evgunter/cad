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
