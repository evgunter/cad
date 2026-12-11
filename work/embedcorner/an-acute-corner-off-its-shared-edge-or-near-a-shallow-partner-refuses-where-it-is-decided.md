---
id: an-acute-corner-off-its-shared-edge-or-near-a-shallow-partner-refuses-where-it-is-decided
kind: issue
title: An acute two-line corner decided by its quadrant leans still refuses in two windows: off a shared edge on the ray guard's half-strength lever, and on a shared edge against a partner folded shallowly off it
status: open
opened: 2026-12-07
priority: P3
cost: M
---


## Finding

Found by the two reviews of PR 8644 (`embedcorner/acute-corner-quadrant`,
2026-12-07): review A's F1 (`origin/embedcorner/review-acute-corner-quadrant-a`,
`review_probe_both_shared_and_windows`) and review B's N-1
(`origin/embedcorner/review-acute-corner-quadrant-b`). Both are completeness
gaps: each refuses or splits, and neither certifies what it should not.
Ground: `present_plane`'s two-line corner (`pieces`,
`crates/topo/src/injective.rs`).

1. **Two spike tests for one decided corner.** At a corner decided convex and
   acute (`in_quadrant`), the sector still runs the ray guard, `ray_inside`:
   `lean(t1 + t2, u)·|e|`. That is about `sin(θ/2)·|e|`, half the decide's
   `|e2|·sin θ`. At ε 1e-9 a 10 m needle 12ε to 20ε wide is decided acute,
   and the quadrant reads it on a shared edge. Yet with the vertex shared
   alone, or nothing shared, the sector refuses it
   `Structural(Stuck::at(vtx))`, which stops the walk. Only from about 25ε
   does it read `Pair`. The refusal is sound, but the reason its code gives
   (neither a spike nor a slit is decided) is false there.
   **What would read it:** at a decided-acute corner, let the decide be the
   only spike test, with the ray guard asked only off the acute path.
2. **A partner folded shallowly off the shared edge.** The quadrant spans a
   quarter turn where the needle spans `θ`. A partner folded `φ` off the
   shared rim meets the quadrant's region only on the rim's line, but its
   cell and the quadrant reach where they stand within the band of each
   other. Review B's probe: one rim shared, the partner folded `1e-3` off
   it. It certifies at `θ = 1e-2`, and at `θ = 1e-4`, and refuses at
   `θ ≤ 1e-6` (a fold of `1e-6` refuses below `1e-2`). The pair does not
   cross.
   **What would read it:** measure first whether any census body reaches
   this. The census door showed no case at PR 8644.
