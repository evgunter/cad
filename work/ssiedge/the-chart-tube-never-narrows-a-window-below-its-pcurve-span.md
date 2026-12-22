---
id: the-chart-tube-never-narrows-a-window-below-its-pcurve-span
kind: issue
title: limb 3's chart tube reads one window per pcurve span at every rung, so a straddle from a coarse span survives the whole ladder
opened: 2026-12-10
priority: P0
cost: H
refs: [a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero]
status: closed
closed: 2026-12-22
pr: 7537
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

Not explained yet: earlier in the same run a 28-box chart ladder on
this pair clears at rung 6.2e-3 (0.063, four reads), before the
at-rest ladder above, which starts at 9.3e-3 and halves, straddles at
4.6e-3. If both read the same pcurve and wall, a wider pad cleared where
a narrower one does not. So they likely read different pcurves (the
march's and the minted edge's description), or different windows.
Settle this first.

So the straddle is the window's size, which is set by the fit's span
count at the run's ε, not a near-tangency. At 1e-6 wall 2 stops the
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

## Parked on PR 7537 (SSIEDGE, 2026-12-11)

Measured on PR 7537's head (`42676799572c`, Ev's one image function,
`sectarms/one-image-function`), with no change to `chart_tube`'s
windows: lily wall 8 reaches `EdgeInFace { SplineFace }` at ε 1e-6,
1e-9 and 1e-12 (report on branch `ssiedge/one-image-function-witnesses`).
The straddle was the at-rest image's coarse uniform spans, which the
function replaces. So the window-split design is not needed. This row
closes on a re-check once 7537 lands, and re-opens only if the tube
still straddles there.

## Closed (2026-12-22, `sectarms/demo-joins-remeasure`)

Re-checked on main `cef6ddf28e`, which holds PR 7537 (the one image
function) and PR 9744 (the tube's windows hull runs of spans, then lay
spans where the runs refuse). At ε 1e-6 lily wall 8's union builds: the
join mints the torus × spline section edge and its at-rest tube clears,
so nothing straddles. It clears at 1e-9 and 1e-12 as well. The union no
longer reaches `EdgeInFace { SplineFace }` either, which was the next stop
when PR 7537's head was measured
(`splice/an-unread-rider-related-only-by-its-own-vertices-refuses`, its
2026-12-11 entry). What the joined body meets next at 1e-6 is its volume:
`quad/a-trim-pieces-one-way-test-refuses-two-demo-joins-at-1e-6`.

A window is still never narrower than a span of its pcurve. What changed
is the pcurve, whose spans now come from the image's own miss. The torus
doors' straddles at a coarse band keep their own row
(`secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band`).
