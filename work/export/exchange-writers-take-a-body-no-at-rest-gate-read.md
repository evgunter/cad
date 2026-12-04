---
id: exchange-writers-take-a-body-no-at-rest-gate-read
kind: issue
title: The STEP writer refuses a null edge by hand and reads neither the rest of tier 2 nor orientation; the STL writer reads neither
status: open
opened: 2026-10-06
priority: P3
cost: M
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

## Part of the STL half (TESSLANE's shell-sign lane, `tesslane/shell-sign-at-export`, 2026-12-04)

`stl::solid_boundary` takes `&topo::AtRestBody<f64>` with the mesh and
the δ it was tessellated at, and answers the mesh where each shell of
the body has an inside in it (`mesh::validate::check_shell_signs`). A
caller that goes through it has had tier 2 and orientation read by the
gate, as the STEP door's callers have; the tour, `demos/wild` and the
acceptance example do. Left open here:

- `stl::write_binary` and `stl::write_ascii` still take any
  `mesh::Mesh` and hold no body, so a caller that tessellates a raw
  `Body` and writes reads no gate. Python's `Mesh.to_stl_*` is such a
  caller (`work/pydoor/python-to-stl-writes-a-mesh-with-no-inside-and-keeps-no-body-to-ask.md`);
- `mesh::tessellate` itself takes `&Body<f64>`.
