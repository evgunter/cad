---
id: tier-3-reads-a-spline-faces-wedge-from-its-jet
kind: issue
title: Tier 3 reads a spline face's wedge and κ_rel from its parametric jet, retiring check 4's and rim_wedge's by-kind exemption (Ev, PR 9191)
status: open
opened: 2026-12-14
priority: P1
cost: H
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
