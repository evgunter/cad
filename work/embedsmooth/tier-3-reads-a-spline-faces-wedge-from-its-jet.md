---
id: tier-3-reads-a-spline-faces-wedge-from-its-jet
kind: issue
title: Tier 3 reads a spline face's wedge and κ_rel from its parametric jet, retiring check 4's and rim_wedge's by-kind exemption (Ev, PR 9191)
status: review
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
  `FaceJet`, `dihedral_side::chart_station_jets`): normal `S_u × S_v`,
  bend `−II(d̂,d̂)/I(d̂,d̂)`, curvature arm the radius of the jet's largest
  principal curvature. A station within the band of an irregular point,
  or a spline face with no image, escalates at the new
  `WedgeRung::Normal` (`WedgeCheck::Normal`; predicate
  `wedge_chart_regular`). A station within the band of a crease run or
  closed seam reads the face's one-sided jet on each side of the line, at
  the line: an edge crossing it transversally meets one normal on both
  sides, and an edge along it meets both. Escalating there instead
  refused thin slabs (`bool6r1_probes`) and closed-spine lofts at
  `1e-6`.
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
- Lofts that turn a ruled edge from convex to concave along its length
  now refuse at rest `MixedDihedral` (D1). The probe for each takes the
  sign of `(n₊ × n₋)·τ̂` along the seam, and that sign genuinely
  changes:
  - the tilted D's bottom arc, +1.0 → −0.17;
  - the tight-bend tube's middle creases, −0.54 → 0 → +0.54;
  - the circle elbow's rim arc, +0.41 → −0.27 → +0.81;
  - the non-uniform degree-2 arc's sub-wall seams, +0.71 → −0.17 → +0.50.

  Their rows in `pinned_corners_at_the_loft_door` and
  `degree1_loft_slabs` re-pin that refusal, each with a probe note. The
  carvetail loft is built to fold, so its two injectivity rows are asked
  on fixture facts after asserting tier 3 refuses it `MixedDihedral`
  first.
- `shell_general_door`'s two spline-capped-box rows and the slow
  `a_stated_wrong_general_row_keeps_its_term_at_f64` red identically on
  origin/main (`green/main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f`,
  `green/main-the-stated-wrong-general-rows-cost-five-minutes-each`).
- Filed: `a-spline-faces-smooth-edge-walk-carries-no-drift-bound` (P3),
  `a-spline-face-at-a-shared-rim-is-read-only-off-one-closed-edge-riding-it`
  (P3),
  `carverest/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`
  (P1).
