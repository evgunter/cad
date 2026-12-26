---
id: open-rim-end-corner-of-a-partial-revolve-does-not-classify
kind: issue
title: blend: a partial revolve's open neck-flare rim ends in a corner battery::corner_at reads as Indeterminate
status: closed
closed: 2026-12-24
opened: 2026-10-06
priority: P0
cost: M
branch: loftmatch/klein-corner
---



## Finding

Witness: the tour's Klein bottle (`demos/tour/src/klein.rs`,
`wall_probes`, wall 2). The sharp-cornered meridian band revolved
PARTIALLY (5 rad) has an open neck→flare rim, a cone×cylinder arc whose
two ends meet the revolve's planar cut faces. `fillet_edges` on the inner
wall's corner at `RF + WALL/2 = 0.325` refuses
`UnsupportedCorner { corner: Indeterminate, policy: Some(RunOutStopAtVertex) }`
at one of those end vertices. The same corner on the FULL revolve (a
closed rim, no end) rolls, and the rolled body has the authored bulb's
volume to nine digits, so the arm and the headroom are not what stops the
partial one: the end corner is.

`battery::corner_at` folds any neighbour edge whose own supports refuse
or escalate into `CornerConfig::Indeterminate` (the comment there,
"the fold is deliberate and it is lossy"), so the refusal does not say
which neighbour failed or why. Whether this corner (two meridian-plane
cut faces against a cone and a cylinder, the rim arc running into them
at right angles) should classify as a transverse cap is the question.

Surfaced when sided radius headroom
(`radius-headroom-reads-a-ball-outside-a-concave-support-as-inside`)
let the bottle's corners past predicate 1. Before that, both revolves
refused `RadiusHeadroom` first.

## What the taker owes

Measure which neighbour edge's resolve fails at that vertex and why. Then
either classify the corner, so the partial revolve rolls as the full one
does and wall 2 retires, or name the refusal the corner actually owes.
- 2026-11-17 — bracket step 3, cut 3 (`band/bracket-end-vocabulary`): the witness moved. The open rim arc's neighbour at its end does not resolve, and `battery::corner_at` now refuses such a curved link in the open-chain door's own words (`UnsupportedChain`, "an open chain link is not plane–plane, ruled, or a band of revolution between two junctions") rather than folding it to an indeterminate end. `klein::wall_probes` wall 2 pins that. The question of whether this end should classify as a transverse cap stands.

- 2026-12-23 — Banded P0 on request in chat: every wall the demos pin as broken is P0, and this is Klein wall 2's row.

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.

**2026-12-24, closed.** The corner classifies as a cut-off. The neighbour
that did not resolve was the meridian edge between a cut face and the cone
or the cylinder, which no arm blends, and it was never needed: the end
face alone decides the end, as it does for a plane–plane or ruled link
(`battery::revolved_section`). A plane square to the rim holds the rim's
axis, so it cuts the torus in the ball's circle and the chamfer's frustum
in a generator. Wall 2 rolls, with the authored bulb's volume by its share
of the turn. The rows are `crates/sweep/tests/blend_partial_revolve_rims.rs`.
An end face off the axis refuses `UnbuiltEnd::ObliqueEndFace`.
