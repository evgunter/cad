---
id: the-chart-tube-never-narrows-a-window-below-its-pcurve-span
kind: issue
title: limb 3's chart tube reads one window per pcurve span at every rung, so a straddle from a coarse span survives the whole ladder
status: open
opened: 2026-12-10
priority: P0
cost: H
design: true
refs: [a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero]
---


Found by the `ssiedge/tube-zero-lower-bound` lane (PR 8922), tracing
lily wall 8 at ε 1e-6 (`demos/tour/src/lily.rs`, the stem × long-leaf
union).

## What

`ssi::certify::chart_tube` (`crates/geom-brep/src/ssi/certify.rs:1608`)
builds one window per span of the section's pcurve: the span's hull,
padded by the rung. A rung of the ladder narrows the pad and nothing
else. So a window's transversality enclosure
(`ssi::enclose::chart_transverse_margin`) is read over at least the
whole span at every rung. Where a span is long enough that `∇f` varies
across its box by more than its value, the enclosure holds zero at
every rung, and the tube escalates (`ssi_tube_transversality_straddle`)
however far the ladder descends.

## Measured

Lily wall 8, `ci-tour` profile, the minted torus × spline section edge
(a scratch example calling `booleans::try_union(lily_stem, lily_leaf_a)`
with the tube's windows printed):

- ε 1e-6: the pcurve has 28 spans. Four adjacent windows near the end
  `mid ≈ -0.95`, about `u ≈ 0.840`, `v ∈ [0, 0.0034]`, straddle at
  every rung, pad 3.5e-4 down to 2.2e-5. Each window's box is about
  1 cm a side in space (x 0.0104, y 0.0076, z 0.0086). There the torus's
  `∇f` reads `(-8.56..-6.46, -9.95..-8.42, -0.170..-0.117)`. With the
  wall's transverse stretch at ≤ 5.12, that width alone accounts for
  most of `φ'`'s enclosure `[-9.71, 1.27]`. Normalised, the ladder
  reads `[-0.144, 0.165]` at its widest rung (9.3e-3) and converges to
  `[-0.1032, 0.0373]` at its narrowest (9.1e-6): the span's own
  enclosure, which no pad reaches below. The union stops in the join:
  `DescriptionUncertified { Escalated { check: TransversalityTube,
  cause: Enclosure [-0.00766, 0.00277], ssi_tube_transversality_straddle } }`.
- ε 1e-9: the pcurve is fitted with 252 spans and the tube clears at
  every rung read (0.0069 at pad 4.5e-3, wider than a whole 1e-6
  window). The union goes on to `EdgeInFace { gap: SplineFace }`, as the
  wall's pin says.
- ε 1e-12: the spatial tube clears (0.843). The union stops on
  `PlaneNurbsHullValue`, as pinned.

The cleared 28-box ladder that read like a contradiction is another
edge's: see the 2026-12-10 section below.

So the straddle is the window's size, which is set by the at-rest
image's span count at the run's ε (`edge_nurbs::general_chart_image`
stops its climb at the first rung whose miss is within ε/16), not a
near-tangency. At 1e-6 wall 2 stops the
tour's probes before wall 8, so no tour pin reads this.

## What closing it takes

The chart tube's window size becomes something the ladder can narrow.
One way: split a straddling span window at its parameter midpoint into
sub-windows, each padded by the rung, until it clears or reaches a
floor. `one_arc`'s chain and the boxes count would read the sub-windows
in order. This is a change to limb 3's tube structure
(`crates/geom-brep/README.md`'s limb 3 paragraph), so it may need a
design pass. Then re-measure lily wall 8 at 1e-6, and
`work/secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band.md`,
whose torus doors straddle transverse poses at 1e-6 in the same way.

## Re-banded P0 (2026-12-10, PR 8922's review)

Lily wall 8 at 1e-6 waits on this row now that
`a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero` is closed, so it inherits that row's band
(`work/README.md`, Priority): `splice/curved-demo-joins-build` and
`sectarms/a-nurbs-face-against-a-torus-has-no-section-arm` name it in
their `blocked_on`.

## 2026-12-10: the cleared ladder is another edge's; both cures are design

Measured by the `ssiedge/lily8-chart-tube` lane at `b0cbd034df`
(before PR 8922's later limb-3 enclosure rule, `896179f3cc`, which is
not re-measured here), `ci-tour`, ε 1e-6,
with each `certify_branch` chart-arm call printed with its lane, its
pcurve's span count, knot domain and end hulls, and its call stack.

**The two ladders read different edges.** The section has two march
branches (`Ends::finish` → `certify_located`, `Lane::Chart`): one of 64
spans, ends at `u ≈ 0.169` and `0.823`, which clears at rung 1.06e-2
(0.0139); one of 106 spans, from `u ≈ 0.8405, v = 0` (the wall's `v = 0`
side), which straddles down to rung 2.6e-3 and clears at 1.32e-3
(0.0118). At rest (`Body::certify_edge_spec` →
`edge_nurbs::residual_nurbs_limbs`, `Lane::AtRest`) each minted edge's
image is re-derived by `general_chart_image`, and every one lands on
the climb's first curved rung (33 feet, degree 5, 28 spans):

- the four cleared 28-box reads (rung 6.16e-3, 0.063) are the edge of
  knot domain `[-0.288, 0]` (and its reverse `[0, 0.288]`), the piece of
  the 64-span branch from `u ≈ 0.169`, certified at `mekr` and again at
  `mef`, with extent 4.93e-2;
- the straddling ladder (from 9.28e-3, extent 7.42e-2) is the edge of
  knot domain `[-1, -0.668]`, the piece of the 106-span branch from its
  `v = 0` end. Its straddling windows are its first spans,
  `ends (-1.0, -0.969)` through `(-0.886, -0.876)` at the widest rung,
  narrowing to the first four.

So no wider pad cleared where a narrower one failed on one pcurve. The
march and the at-rest certificate do read different pcurves of the
straddling edge: the march's is refined by its certificate (106 spans
over the branch, its end span `v ∈ [0, 0.00059]`); the at-rest image is
fitted to ε/16 and no finer (28 uniform spans, its end span
`v ∈ [0, 0.0021]`, 3.6 times longer). Neither is wrong by its own
rule: the image's stop reads the fit's miss, and the margin there is
genuinely small (the march clears at 0.0118; at rest edge A clears at
0.0090 to 0.0178 once fine enough), so it needs spans the fit does not.

**What clears it** (scratch knobs, not committed; each applied to every
at-rest chart edge of the run). Edge A is this row's, `[-1, -0.668]`;
edge B is the next piece of the same branch the join certifies,
`[0, 0.668]` (and its reverse), reached only once A clears.

| at-rest image | edge A's ladder | edge B's ladder | the union |
|---|---|---|---|
| as today: 33 feet, 28 spans | straddles to 9.1e-6, `[-0.103, 0.037]` | not reached | this row's refusal |
| climb held to 65 feet, 60 spans | clears at 5.8e-4 (0.0090) | straddles to 1.4e-5, `[-0.032, 0.111]` | the same refusal, B's margin |
| climb held to 129 feet, 124 spans | clears at 1.16e-3 (0.0178) | clears at 9.2e-4 (0.0035) | `EdgeInFace { gap: SplineFace }`, 61 s |
| climb held to 257 feet, 252 spans | clears at 2.32e-3 (0.0069) | clears at 1.84e-3 (0.0069) | `EdgeInFace`, 81 s |
| 28 spans, each cut in 2 by exact knot refinement (56) | straddles to 9.1e-6, `[-0.095, 0.0007]` | not reached | this row's refusal |
| the same, cut in 4 (112) | clears at 5.8e-4 (0.0085) | straddles to 1.4e-5, `[-0.0185, 0.107]` | the same refusal, B's margin |
| the same, cut in 8 (224) | clears at 1.16e-3 (0.0106) | clears at 1.15e-4 (0.0010) | `EdgeInFace`, 70 s |

`EdgeInFace { gap: SplineFace }` is where ε 1e-9 stops, as the wall's
pin says: past this row, wall 8 at 1e-6 meets the same next wall.

**No contained fix exists on SSI ground, and the route is already
decided.** `sectarms/a-node-arcs-chord-misses-its-at-rest-chart-image`'s
"Decided" section (Ev, PR 7032) makes the image one partner-blind
function of the carrier, the wall and the band, interpolated on the
carrier's own knots and refined by knot insertion where its miss asks,
called by the trace, the mint and rest alike; the uniform 33-to-257 climb
goes. That is the measured cause here: rest reads the climb's uniform
28 spans where the trace read its own, certificate-refined ones. Built,
the at-rest image of edge A would sit on its carrier's knots. Whether
those are fine enough near the `v = 0` end is not measured (the minted
carrier's span count was not printed); if the carrier keeps the march's
spans there (its end span `v ∈ [0, 0.00059]`), rest reads the windows
the march cleared at 1.32e-3. So this row waits on that build, and the
first thing its lane owes is that measurement on lily wall 8 at 1e-6.

Short of it, each cure below changes a ratified clause:

1. *The at-rest image climbs past the fit's own stop where the tube
   needs it* (a stop that also reads the tube, or a climb the
   certificate drives as the march's `refine_by_certificate` does).
   The image is the one "the pcurve mint climbs to for the same
   carrier" (`crates/geom-brep/README.md`, limb 3's paragraph;
   `edge_nurbs`'s module doc), which `pcurve_cache::general_image_lane`
   shares, and refusal there is "typed, never a retry loop". Acts in
   `edge_nurbs::general_chart_image` (isotail/select ground), and the
   pcurve row's image moves with it. Cost: two more climb rungs of foot
   projections on every curved-partner edge that reaches them.
2. *The chart tube narrows a window below its span* (this row's first
   proposal): the window splitting above. Exact refinement needs eight
   sub-windows per span here, and edge B then clears only at 1.15e-4
   with 0.0010, where the refitted 124-span image clears it at 9.2e-4
   with 0.0035 (why the refit reads tighter is not measured). Acts in
   `ssi::certify::chart_tube` and the accounting that banks its
   windows; changes limb 3's tube structure.
3. A hybrid of the two: on a straddle at rest, refine the image's
   straddling spans only (knot insertion is evaluation-invariant, so
   the image is the mint's curve and only its windows narrow). It
   reads as 2 and inherits 2's thin margin.

Option 1 is the decided route's interim shape and is overtaken by it;
2 and 3 change limb 3 and are a design fork, owed a designer pass only
if the decided image, once built, still straddles here. The torus doors' row
(`work/secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band.md`)
is worth re-measuring against whichever is chosen.
