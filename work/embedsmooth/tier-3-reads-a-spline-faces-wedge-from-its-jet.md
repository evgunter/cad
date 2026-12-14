---
id: tier-3-reads-a-spline-faces-wedge-from-its-jet
kind: issue
title: Tier 3 reads a spline face's wedge and κ_rel from its parametric jet, retiring check 4's and rim_wedge's by-kind exemption (Ev, PR 9191)
status: dispatched
opened: 2026-12-14
priority: P1
cost: H
branch: embedsmooth/spline-jet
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
  chart's jet at the edge's stored pcurve point (`SideImage`,
  `FaceJet`, `dihedral_side::chart_station_jet`): normal `S_u × S_v`,
  bend `−II(d̂,d̂)/I(d̂,d̂)`, curvature arm the radius of the jet's largest
  principal curvature. A station within the band of an irregular point or
  a crease line, or a spline face with no image, escalates at the new
  `WedgeRung::Normal` (`WedgeCheck::Normal`; predicates
  `wedge_chart_regular`, `wedge_chart_crease`).
- The by-kind exemption in check 4 and `RimRouting::SplineFace` retire;
  the shared-rim routing reads a spline face through `rim_image`.
  `TransverseNotIntrinsic`/`TangentNotIntrinsic` stay off spline-beside
  edges.
- Witnesses: the lune loft's seam classes `End(Cusp)`, marked
  `SmoothUnderdetermined`, both ends tied; the disagreeing-sections loft's
  seam classes `Crease(Convex)`, the cusp section's cap corner the one
  tied vertex (`crates/sweep/tests/a_swept_cusp_is_legal_at_rest.rs`).
- Census: every spline-beside edge the logged census reached (about
  7,200 readings over editor-core's slow set and sweep, step-import,
  verbs, topo and geom-brep, each run cut at 58 minutes) classes Crease,
  Seam or End; the only in-band readings were rowless or corrupt test
  walls (now read on their derived pcurve where one derives).
- Stopped before the PR: a later focused run reds lofts the loft door
  pins as building. `pinned_corners_at_the_loft_door` (the tilted D, the
  tilted circle elbow, the tight-bend tube, the elbow's spellings) and
  `degree1_loft_slabs::an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two`
  refuse `MixedDihedral`; the tilted D's bottom arc edge is read off the
  wall's jet turning from convex to concave where its rulings cross the
  cap's plane (probed: the stored rows land on the carrier to 5e-16).
  `shell_general_door`'s spline-capped box restates its cap edges with
  another description, and the carvetail loft now refuses at tier 3
  before injectivity is asked. Whether these are D1's mixed refusal
  (the loft door then has to refuse them first) or a misreading is the
  orchestrator's call before this row goes on.
- Filed: `a-spline-faces-smooth-edge-walk-carries-no-drift-bound` (P3),
  `a-spline-face-at-a-shared-rim-is-read-only-off-one-closed-edge-riding-it`
  (P3).
