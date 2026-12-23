---
id: a-nurbs-face-against-a-torus-has-no-section-arm
kind: issue
title: A NURBS face against a torus face has no C5 section arm, so lily wall 8 (the leaf grown out of the stem) cannot join once its spline seams cross
opened: 2026-10-29
priority: P0
cost: H
refs: [a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm, a-spline-span-against-a-curved-face-is-not-dispatched-to-the-composite]
status: closed
closed: 2026-12-22
---


Filed by SPLICE's lily-one-loft lane (2026-10-29), which re-spelled lily
wall 8 as the leaf growing out of the stem (`[ev]` PR 5990, question 3).

## What

Lily wall 8 (`demos/tour/src/lily.rs`, `wall_probes`) unions the lower
stem (`lily_stem`, a `tube_along_arc` torus segment, ring 5, tube 0.06)
with the long leaf (`lily_leaf_a`, one loft of lens sections) where the
scene stands the leaf's base in the tube. The tube's wall crosses the
leaf's NURBS ridge and keel walls in one loop about the base section,
steeply all round (the crossing's sine is 0.95 or more off the authored
numbers), and cuts the inner margin's two tip seams.

Today the union refuses first at the curved crossing lane, a spline
seam of the leaf against the torus wall:
`EdgeCarrierUnsupported { operand: B, face_of: A, site: CurvedCrossing }`
at ε 1e-9 and 1e-6 (SPLICE's
`a-spline-span-against-a-curved-face-is-not-dispatched-to-the-composite`).
Behind it is this pair's face × face section. C5's table
(`crates/geom-brep/README.md`, the rung list) has rung-3 arms for
plane×NURBS and NURBS×NURBS and the torus pairs with sphere, cylinder
and torus; NURBS×torus is among "every other pair", which refuses.

## Open

Not yet measured, since the crossing lane refuses first: whether the
section is what refuses once SPLICE dispatches the spline span. How
the section is certified is the same open design read as the cone and
sphere row's (`a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`);
the torus certificate and the critical gap (`pair_section::gap`) are the
torus side's existing pieces.

## Covered (2026-10-31)

Ev decided the NURBS × implicit arm on PR 6121
(`a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`, `## Decided`),
and the torus is in its first roster. This row stays open as lily wall 8's
consumer pin, closed by the unit that builds the curved partners.

## Correction (2026-11-02, the NURBS arm's phase 0)

On main `72c637c`, lily wall 8 no longer stops at SPLICE's spline-span dispatch. It now stops at `GermSectionSpiric`, a plane × torus frame (SECTSITE's `c5-plane-torus-cone-cylinder-arms`). That is the next gate before this row's arm is reached.

## Re-banded P0 (2026-11-03)

Lily wall 8's stop once `c5-plane-torus-cone-cylinder-arms` (re-banded P0 today) clears, and its arm is the torus partner of the P0 NURBS × implicit arm, which Ev's ruling on PR 6121 builds curved partners first. A blocker inherits the band of what waits on it (`work/README.md`, Priority); tracked in `work/splice/curved-demo-joins-build.md`.

## The arm is reached first now (2026-11-12, CLEAVETAIL's lily-wall8 lane)

Since PR 6862 the join's germ mint carries the torus wall × the leaf's
ridge wall before the join frames the plane × torus germ, so lily
wall 8 now stops at this row's pair: `GermSectionUnbuilt { a_kind:
Torus, b_kind: Nurbs, why: Refused(Unaccounted { cause: "ssi: the
exhaustiveness subdivision exceeded its 200000-cell budget …" }) }`,
at ε 1e-9 and 1e-6 (bisected: `c8c2b4f70b`, the merge's first parent,
still stops at `GermSectionSpiric`; the merge `7d83cdff9e` stops here).
The whole reading's accounting spends its budget clearing a region of
the wall a centimetre from the thin torus, before it reaches the
section: SSIARITH's
`the-chart-accounting-clears-a-thin-torus-only-in-sub-millimetre-cells`,
now a blocker of this row beside the plane × torus arm, which still
stands behind it in the join.

## Re-measured on the plane × torus one-lever branch (ORBIT, 2026-11-24)

On `orbit/plane-torus-one-lever` (PR 7713, which retires
`GermSectionSpiric`), at ε 1e-9 and at the tour's own scalar, lily
wall 8 stops at this row's pair:

`GermSectionUnbuilt { a_face: 3v1, a_kind: Torus, b_face: 3v1, b_kind:
Nurbs, why: Refused(Unaccounted { cause: "ssi: the exhaustiveness
subdivision exceeded its 200000-cell budget — refused rather than
truncated" }) }`

That is the pin in `demos/tour/src/lily.rs`, and the 2026-11-12 entry
above. The 2026-11-02 correction's `GermSectionSpiric` stop is gone
with that refusal. Past this pair, the leaf's tilted lower cap against
the tube is the section value's carried section, not a frame refusal.

## The arm's section is accounted (2026-11-25, SSIARITH)

`ssiarith/thin-torus-exclusion` reads the torus's quartic over a box in
its factored form, so the accounting clears a cell at the cell's own
distance from the tube (`work/ssiarith/the-chart-accounting-clears-a-thin-torus-only-in-sub-millimetre-cells.md`,
closed). At ε 1e-9 and the tour's own scalar, lily wall 8's torus ×
spline sections now build, and the union stops later, at the pierce
pass: the leaf's other NURBS wall cannot say whether it holds the
pierce point (`HeldPierceUnbuilt`, `placed: false`). This row is
re-parked on that stop,
`work/splice/lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass.md`.
At the K sweep's scalar the pin still reads `NoMarch`. — (SSIARITH orchestrator)

## Re-parked (2026-11-30, SPLICE)

`lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass` closed with PR 7872, which takes lily wall 8 past the pierce pass. The wall's next stops replace it as blockers. At 1e-9 it stops at `splice/an-unread-rider-related-only-by-its-own-vertices-refuses`, and at 1e-6 at `ssiedge/a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero`. — (SPLICE orchestrator)

## Re-parked (2026-12-10, PR 8922)

`ssiedge/a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero` closed with PR 8922. At 1e-6 lily wall 8 now escalates on the minted section edge's chart tube, whose span-sized windows hold zero at every rung: `ssiedge/the-chart-tube-never-narrows-a-window-below-its-pcurve-span` replaces it as the blocker.

## 2026-12-17 — a blocker pruned by SECTTORUS's c5 survey

`c5-plane-torus-cone-cylinder-arms` closed and is off `blocked_on`: lily wall 8's tilted cap is read on the section value's march, and wall 8 builds at ε 1e-9 (`demos/tour/src/lily.rs` `wall8_measures`). Whether this row's own NURBS × torus arm is now carried, so that the row itself closes, was not measured.

## Closed (2026-12-22, `sectarms/demo-joins-remeasure`)

The arm is carried. `pair_section::spline_implicit` takes a torus as a
partner beside the plane, cylinder and sphere (Ev's NURBS × implicit arm,
PR 6121), and `edge_nurbs::residual_nurbs_limbs` certifies its chords at
rest. On main `cef6ddf28e` this row's consumer, lily wall 8, gets its
torus × spline sections, mints its edges and passes the join at every ε:

- 1e-6: the union builds and meshes closed; its volume refuses
  (`quad/a-trim-pieces-one-way-test-refuses-two-demo-joins-at-1e-6`);
- 1e-9: the union builds, meshes closed, and measures 0.0579238 ± 1.7e-6 m³;
- 1e-12: the union is built and refused at its result's volume
  (`a-trimmed-faces-round-cost-does-not-count-its-images-own-knots`).

Neither stop left is the section's. Of the two blockers,
`ssiedge/the-chart-tube-never-narrows-a-window-below-its-pcurve-span`
closed with this row, and
`splice/an-unread-rider-related-only-by-its-own-vertices-refuses` no
longer reaches the wall. At the K sweep's scalar the section still
refuses `NoMarch`, which is
`the-torus-spline-germ-section-has-no-march-lane-at-the-recording-scalar`'s.
