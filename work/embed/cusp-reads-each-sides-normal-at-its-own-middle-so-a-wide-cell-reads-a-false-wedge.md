---
id: cusp-reads-each-sides-normal-at-its-own-middle-so-a-wide-cell-reads-a-false-wedge
kind: issue
title: cusp reads each presented side's normal at its own middle, so a wide cell across a transverse crossing reads a wedge of 0 or 2π
status: open
opened: 2026-12-02
priority: P2
cost: C
---

## Finding

Found by EMBEDCHART's `embedchart/chart-image` (PR 8050). That unit has
the plane present its side along a spiric (`Form::Row`), so
`injective::presentation_rows::a_torus_folded_back_across_its_caps_plane_is_not_certified`'s
wide fold cell (`u ∈ (−1.6, 1.0)` round the tube) now reaches
`departure`'s last step with both faces presented. `cusp` (`injective.rs`)
reads `Presented::shared_normal` of each side at the middle of the side or
curve *that side* presents. The two middles are different points of the
shared curve, and in this cell the torus's middle is where the tube turns
back, so the outward normals read opposed, `SELF_INTERSECTION_CUSP` decides
`Zero`, and the pair is `Outcome::Cusp` for a plane that crosses the torus
transversally.

Nothing certifies on it: `clearance`'s walk reads `Cusp` as a split below
`CUSP_DEPTH`, and refuses `SecondOrder` past it. The cost is a refusal
past that depth where a split would have run on: conservative, but a false
geometric claim with a typed refusal attached. That unit re-pins the row
to `Split | Cusp`.

## What a fix needs

The two normals read at one point of the shared curve (or at the cell's
own part of it), or the reading refused where the presented sides' middles
are not decided near one another.
