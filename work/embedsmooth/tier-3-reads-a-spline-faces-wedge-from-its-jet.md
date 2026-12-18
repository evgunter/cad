---
id: tier-3-reads-a-spline-faces-wedge-from-its-jet
kind: issue
title: Tier 3 reads a spline face's wedge and κ_rel from its parametric jet, retiring check 4's and rim_wedge's by-kind exemption (Ev, PR 9191)
status: closed
opened: 2026-12-14
priority: P1
cost: H
branch: embedsmooth/spline-jet
closed: 2026-12-14
---


## Ruling

Ev, on `[ev]` PR 9191 (2026-12-14): "nice, sounds good! no opinion on
ordering, as long as it doesn't get dropped (e.g. if you're not doing it
it should be at least P1)". The PR's geom-brep README edits (C7, O2, O5,
the prefer-intrinsic paragraph) state the change; this row builds it.
Order chosen by the orchestrator: this row lands first, then the
second-order arm (`the-second-order-arm-certifies-a-declared-wedge-0-edge`),
which also waits on EMBED's PR 8634. No interim guard is needed that way.

## What

`geom_brep::tangent_jet` reads a face's normal and normal curvature
through `implicit_gradient` / `implicit_hessian_form`, which poison on a
NURBS surface, so check 4 (`crates/topo/src/validate.rs`) and the
shared-rim routing (`rim_wedge`, `RimRouting::SplineFace`) exempt every
edge beside a `Nurbs` or `Approx` face by kind (`Unmarked`). A spline face
has an exact normal and second fundamental form from its derivatives.
Read them from the parametric jet at the edge's pcurve point, for every
kind, and class and mark the edge as for an analytic face: D1's
jet-determinate test applies, an in-band κ_rel ("In-band κ_rel
escalates"), lamina or mixed edge refuses at rest.

## Owed

- A census, first, of bodies that pass at rest today only by the
  exemption (which would refuse after), with each one's reading.
- Not in scope: the prefer-intrinsic must-carry demand
  (`TransverseNotIntrinsic`) stays off spline-beside edges (the README
  says so); that is its own row if wanted.
- Code notes that describe the exemption change with the code:
  `validate.rs`'s check-4 header and in-loop note, the
  `TransverseNotIntrinsic`/`TangentNotIntrinsic` docs, `rim_wedge.rs`'s
  `SplineFace`, `rest_facts.rs`'s module doc.
- Witness 2's tied vertex (Ev confirmed with the PR): legal where the
  tie is jet-determinate; check that `tied_vertex` keeps it as a tie.

## Built (branch `embedsmooth/spline-jet`)

- Check 4's whole-edge fold reads a spline face at each station off its
  chart's jet at the edge's image on it (`SideImage`, `FaceJet`,
  `dihedral_side::chart_station_jets`): normal `S_u × S_v`, bend
  `−II(d̂,d̂)/I(d̂,d̂)`, curvature arm the radius of the jet's largest
  principal curvature (`curvature_arm::chart_jet_arm`, the one
  spelling). The image is the stored pcurve row, else the one derived at
  rest, through one function every wedge door and the rim routing share
  (`edge_wedge::spline_image`).
- Each station's jet is gated: within the band of an irregular point by
  a one-point estimate (`dihedral_side_regular`, which bounds nothing),
  and on the tangents' conditioning (`wedge_chart_conditioning`); either
  escalates at `WedgeRung::Normal`. A face given no image escalates at
  `WedgeRung::Image`, a kernel gap (`End::NotYet`), not a defect.
- A station whose chart parameter lies on a crease run or a closed
  seam (`wedge_chart_line`, `wedge_chart_closed`) reads the face on the
  side the walk comes from and the side it leaves on: across the line
  where its image crosses it (`wedge_chart_crossing`), and on its loop's
  side, both times, where it runs along it (`wedge_chart_loop_side`).
  A line near the station in space but not in the chart is another sheet
  and escalates (`dihedral_side_crease`).
- **What it certifies.** What the stations prove stands: a class or
  sign that changes between them refuses `MixedDihedral`, a lamina
  refuses, an undecided station escalates. What they only agree on
  (a crease, seam or wedge end at every station) certifies nothing,
  because no bound carries a station's reading across a span of a
  spline face's image: the fold escalates at `WedgeRung::Span`, and
  check 4 leaves the edge `Unmarked` with no class and no finding, the
  by-kind exemption's posture. Review A of PR 9264 measured why: the
  tilted D at (θ 0.7, h 0.1) reads `Crease(Concave)` at every station
  and is mixed between its vertex and station 1. The bound is the P1
  `a-spline-faces-smooth-edge-walk-carries-no-drift-bound`.
- The by-kind exemption in check 4 and `RimRouting::SplineFace` retire.
  The rim routing reads `RimRouting::ChartUnread` where it reads no
  class (no image, an unread normal, or only the stations' agreement),
  which the Boolean refuses `TangencyUnsupported`, as before.
  `TransverseNotIntrinsic`/`TangentNotIntrinsic` stay off spline-beside
  edges.
- Witnesses (`crates/sweep/tests/a_swept_cusp_is_legal_at_rest.rs`):
  the lune loft's seam and the disagreeing-sections loft's seam pass
  unjudged, `Unmarked` with no class.
- Census (before the span fallback): 7,244 spline-beside readings over
  158 test invocations, across editor-core's slow set and sweep,
  step-import, verbs, topo and geom-brep, each run cut at 58 minutes:
  6,499 `Crease`, 721 `Seam`, 4 `End`, 20 in band (rowless or corrupt
  test walls, now read on their derived pcurve), no `Mixed` and no
  lamina. It did not reach the loft rows below, and it logged no rim
  routing, so it is no census of what refuses.
- Lofts whose ruled edge turns from convex to concave at its stations
  refuse at rest `MixedDihedral` (D1), each probed (`(n₊ × n₋)·τ̂` along
  the seam): the tilted D's bottom arc, the tight-bend tube's middle
  creases, the circle elbow's rim arc. The non-uniform degree-2 arc's
  sub-wall seams refuse too, but there the loft builds the wrong body:
  G1 at every section row, creased up to about 4.7° between rows
  (P1 `lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections`). Their rows in `pinned_corners_at_the_loft_door` and
  `degree1_loft_slabs` re-pin that refusal; the carvetail, built to
  fold, is asked on fixture facts after asserting it.
- Reds that reproduce on origin/main:
  `green/main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f`,
  `green/main-the-stated-wrong-general-rows-cost-five-minutes-each`.
  The fan-mev row's red at the default ε
  (`green/main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps`)
  is measured and closed: its pin read a tie the split takes apart.
- Filed: `a-spline-faces-smooth-edge-walk-carries-no-drift-bound` (P1),
  `a-spline-face-at-a-shared-rim-is-read-only-off-one-closed-edge-riding-it`
  (P3),
  `carverest/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`
  (P1, its remedy an open design fork),
  `lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections` (P1).
