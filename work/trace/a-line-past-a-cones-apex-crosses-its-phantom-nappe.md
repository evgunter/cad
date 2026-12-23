---
id: a-line-past-a-cones-apex-crosses-its-phantom-nappe
kind: issue
title: A piece past a cone's apex crosses the carrier's other nappe, which the face does not hold
status: closed
opened: 2026-10-29
closed: 2026-12-23
branch: trace/cone-face-nappe
pr: 10106
priority: P1
cost: M
---


Found by INTENT stage 6 PR C's review (`work/intent/a-sketch-continues-tangent-to-a-surfaces-trace.md`, PR #6043). The orchestrator's note asked for one probe of the cone arm. The far generator's crossing is certified: a line across a revolved cone above its apex enters at `x = -1/2` and leaves at `x = 1/2`, exactly.

A cone's carrier is a double cone: its implicit residual vanishes on both nappes (`plane_misses`, `crates/topo/src/boolean/trace.rs:505`, "every cone, whose locus is double"). The trace door reads the carrier, not the face (its module docs). So a line drawn past the apex, across the nappe the face does not hold, also enters at `x = -1/2` and leaves at `x = 1/2`.

The probe: a triangle `(0,0)-(1,1)-(0,1)` revolved about `y`, traced on the frame through its axis; lines from `(-2, ±1/2)` along `+x`. The door's answer agrees with its documentation, but a sketch running onto a crossing there runs onto no point of the face.

**Done when** a cone's crossings are only those on the face's nappe, the apex's side read from the face's own parameter range, and a row shows a line past the apex finding none.

## Closed

The trace door (`topo::boolean::trace`) reads a cone face's own nappe. `ray_crossings`, `ray_crossings_to` and `circle_crossings_to` take the nappe the face holds beside its sense (`Option<Nappe>`, `None` the whole carrier), and `meetings` drops each meeting whose station from the apex is decided on the other nappe (`on_nappe`, row `trace_cone_nappe`); a solved touch there grazes nothing. The nappe is the face's, read off its corner stations by the one face-level decider (`face_held` over `offset_nappe::face_nappe_reading`), so the apex's side is decided, not guessed: a corner in the sliver band refuses `Escalated`, and a face whose corners stand on both sides of its apex (or all at it) reads the whole double cone, as it holds both nappes. A meeting whose station decides zero, within the band of the apex, refuses `TraceFault::Apex`; at the probe's scale the crossing reading's own apex screen (`curve_face_pose_cone_apex`) and its root separation (`curve_face_pose_kappa`) refuse such a line first, measured on a cone of half-angle `π/2 − 0.01` with lines from 2 to 50 coincidence bands off the apex. `editor_core::TracedFace` carries the face's nappe (`nappe`), read where the evaluation reads the face (`eval/wire/trace.rs`), and every step reading a trace passes it.

Rows: `topo`'s `boolean::trace::nappe_rows` (a line past the apex finds none beside the face's nappe finding its two, and the mirror image; a circle on the other nappe; a graze of the other nappe; the apex band; the face's nappe off its corners), and `editor-core`'s `intent_s6_c_trace::a_line_past_a_cones_apex_finds_no_crossing` (the probe end to end: from `(−2, 1/2)` the piece enters at `x = −1/2`, from `(−2, −1/2)` it refuses `NoSuchCrossing { found: 0 }`). Both measured at the default ε, 1e-6 and 1e-12.

Sweep, for carriers whose implicit locus is wider than the face in this door: the cone (fixed); a cone face cut at both ends (a frustum, the same nappe read off its corners: fixed with it, pinned by `a_cone_faces_held_nappe_is_its_own`); the plane, cylinder, sphere and ring torus are one sheet, read past the face's edges by the door's contract; the spindle sheet's residual vanishes on its sheet alone (`Surface::Spindle`'s docs); splines and approximations refuse before the reading. Left: the other nappe's refusals and `plane_misses`, filed as `work/trace/a-reading-refused-on-a-cones-other-nappe-refuses-the-faces-trace.md`.

