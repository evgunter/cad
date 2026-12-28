---
id: exchange-writers-take-a-body-no-at-rest-gate-read
kind: issue
title: step-export still spells refusals for bodies its door cannot be handed (EmptyLoop, Corrupt, the placeholder half of UnsupportedSurface): restate them as invariants of AtRestBody
status: closed
opened: 2026-10-06
priority: P4
cost: E
closed: 2026-12-26
branch: export/easy-step
---



Found by the sweep of CLEAVE's
`split-answers-an-inside-out-operand-with-two-inside-out-halves`
(branch `cleave/split-operand-gate`), whose class is a door that reads an
input body with a hand-written scaffolding check, or none.

- `step_export::step_string` / `write_step` take `&Body<f64>` and refuse
  a null edge by hand (`writer.rs`, the `CurveGeom::NullScaffold` arm →
  `StepExportError::NullScaffoldEdge`); the crate doc promises
  "mid-surgery bodies" refuse. Nothing reads the rest of tier 2 (a
  strut, an empty loop, a split shell) or orientation, so a strut-bearing
  or inside-out body would be written as a solid.
- The STL writer reads neither.

**Unmeasured**: what each writes for the slit dome of
`crates/sweep/tests/pole_slit_window.rs` and for the clockwise wedge of
`crates/topo/tests/split_operand_gate.rs`. The repair shape is the
Boolean's and the split's: take `AtRestBody`, or read tier 2 and check 7
at the door (`AtRestBody::gate_unverdicted`) and refuse typed, so the
hand-written null-edge arm becomes an invariant.

## The STEP half (PRED S18, PR 5684, 2026-10-25)

`step_export::step_string` / `write_step` now take
`&topo::AtRestBody<f64>`, so tier 2 and orientation (check 7) are read
by the caller's gate and an inside-out or strut-bearing body cannot
reach the writer (`crates/step-export/tests/export.rs`,
`an_inside_out_body_refuses_at_the_gate_not_the_writer` and
`a_mid_surgery_body_cannot_reach_the_writer`). Left open here:

- the STL half, unchanged;
- the writer's mid-surgery arms are now unreachable through the public
  door and still spelled as refusals: `StepExportError::NullScaffoldEdge`
  (`writer.rs`, the `CurveGeom::NullScaffold` arm), `EmptyLoop`, and the
  placeholder half of `UnsupportedSurface` (`"nurbs placeholder"`).
  Each wants restating as an invariant of the door's type, with the
  writer's unit rows that build a `Writer` over a raw `Body` re-read.

- 2026-11-02 — moved from REIMPORT to EXPORT by `git mv` when REIMPORT merged into EXPORT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and REIMPORT had fallen far under it).

## What is left (2026-12-24, tracker clean-up)

The STL half is gone: its writers take only a `mesh::Bounds`, a mesh `mesh::read_bounds` showed to bound a region with its triangles facing outward, so no inside-out or open mesh reaches them (`crates/stl/src/lib.rs`). `NullScaffoldEdge` is gone as well. The STEP writer's arms are what is left.

## Merged from `export-error-arms-delegate-no-recourse` (2026-12-24)

`Corrupt { what }` renders `corrupt body ({what})` with no recourse. Read each of its sites: one an `AtRestBody` rules out becomes an invariant, and one a caller can still reach says what to do. Nothing was found pinning the text. (P3 to P4: no public door reaches these arms, so what is left is code hygiene.)

## Closed

2026-12-26, branch `export/easy-step`. Each site was read. All of `Corrupt`'s but one were a key or a cycle that tier 1 resolves, or a shell with no faces, which tier 1 refuses; the other asked an analytic surface for its frame, which each has. `EmptyLoop` and `NoCarrierEdge` are tier 2's. All three variants are gone, and the writer holds the `AtRestBody` itself, so these are invariants of its type (`held`, `crates/step-export/src/writer.rs`). `UnsupportedCurve`'s "periodic b-spline read whole" was unreachable too, by `EdgeCurve::carrier`. The placeholder surface had already gone.

A caller still reaches `UnsupportedSurface` (a spindle or approximating face) and `NothingToExport` (the empty body), and both now say what to do.
