---
id: point-in-loop-row-names-name-the-wrong-walk
kind: issue
title: the point_in_loop_* K rows are the crate-private corner walk's and the public point_in_loop's arc walk raises point_in_arc_loop_*: the telemetry names read backwards against the function names
status: closed
opened: 2026-10-03
closed: 2026-12-24
priority: P4
cost: E
---


Found by the PR 3917 review (S1). Since that PR, the public door
`topo::point_in_loop` (`splitting::containment`) reads a loop on its
edges' carriers. On a loop of lines it drops to the crate-private
corner-polygon walk `point_in_vertex_polygon`, whose rows are
`point_in_loop_{segment,boundary,side,advance,arm}` (`containment.rs`'s
`ROWS` and `polygon_walk`'s arm literal). On any arc it raises
`point_in_arc_loop_*` (`WALK_ROWS`, `ARC_LOOP_ROWS`, `carrier_walk`). The
public door's own plane certification raises
`point_in_loop_{normal,plane,query}`. So a K-REPORT reader has to know
that "the `point_in_loop` rows" means the lines-only polygon walk, not
the function of that name.

**Not renamed in 3917 on purpose.** Goldens, k-lint baselines and
`boolean::decision_words` (`boolean/mod.rs`) key on these names. A
rename is a roster change and needs re-baselined K figures.

**Fix shape.** Rename the polygon walk's five rows to name it (say
`point_in_polygon_*`), or rename the arc rows to the public door's
name. Either way, do it in one PR with the K-REPORT roster entry, the
`predicate-dimension-audit.md` rows, `decision_words`, and the k-lint
baseline re-derived per the K-REPORT runbook.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P3 → P4: row names that say the wrong walk: naming hygiene, P4 by `work/README.md` Priority.
- Moved to CLEAVETAIL (`work/cleavetail/`) by `git mv`, id and body unchanged: the track opened for CLEAVE's P3 and P4 tail: refusal stories, guards that cannot go red, latent soundness and hygiene. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## Closed (2026-12-24, tracker clean-up): fixed

The `point_in_loop_*` row names are gone from the walk. Its decisions are the enum `topo::containment::LoopRead`, whose variants say which walk they belong to (`PolygonSegment`, `PolygonBoundary`, `PolygonSide` against the `Arc*` arms).
