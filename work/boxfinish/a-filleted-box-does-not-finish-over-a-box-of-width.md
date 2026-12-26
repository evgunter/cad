---
id: a-filleted-box-does-not-finish-over-a-box-of-width
kind: issue
title: A box filleted on its four vertical edges does not finish at Sym<Interval> over a box of width - a blend face's chart junction escalates its volume
status: closed
opened: 2026-12-20
closed: 2026-12-24
priority: P3
cost: M
refs: [a-faces-loop-reads-each-joint-off-the-body, a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door]
---

Filed by FACELOOP U1 (`faceloop/joint-off-the-body`), whose lane rows
read a filleted box's top at every lane and cannot read it at this
one: the fillet does not build there, so the joint read is never
reached.

**The witness.** A box `w × h × d` (`2 × 1.5 × 1`), extruded from a
`Rectangle`, with its four vertical edges (`RoleSeg::LateralEdge`)
filleted at `f = 0.2`, each a free length of tolerance `Uniform ±1e-9`
(`crates/editor-core/tests/a_faces_loop_reads_each_joint_off_the_body.rs`,
`a_filleted_box`, pinned by
`a_filleted_box_refuses_over_its_box_at_a_blend_faces_volume`). It
builds at `f64`, at `Interval` and in the door's replay
(`coincide::with_replay_session`, `Sym<f64>`, every variable a
symbol), and its top reads eight stored tangent joints there. At
`Sym<Interval>` over the analyzed box (`analysis::analyzed_box`, the
box the bore pin `a_bore_taken_alone_is_smooth_at_its_seams_interval`
reads over), the fillet refuses at its finish (measured on the
branch's merge of main `100bd0f6687`, ε 1e-9):

```
Blend { verb: Fillet, error: NotFinished { findings: [VolumeUncomputable {
  solid: SolidKey(1v1), source: Face { face: FaceKey(15v1), source:
  Escalated { cause: Indeterminate { margin: Enclosure { lo: 0.0,
  hi: 1.9e-8 }, band: (1e-9, 1e-8),
  predicate: "props_chart_junction_closed" }, check: Inventory } } }] } }
```

Face `15v1` is the blend face of the first fillet, a cylinder of
radius `f` (`RoleSeg::BlendFace` of the box's first lateral edge).
With `f` the literal `0.2` the refusal is the same, margin
`[0, 1.3e-8]`. So tier 3's volume reads the blend face's chart
junction (`geom-brep` `props/closure.rs`, `require_junction_closed`)
over an enclosure about the box's width wide, and escalates where the
loop closes by construction. Not diagnosed: which junction, and
whether the gap loses the box's dependencies or is levered so it
cannot shrink below the box's width.

**What it was.** Before PR 9656 merged, the same fillet refused
earlier, at the blend's surgery: the contact edge's tangency
certificate (`CertCheck::TangentHull`, `tangent_gap_hull_sup`) read
`[-2.0e-9, 2.0e-9]` (literal radius) or `[-8.0e-9, 8.0e-9]` (free
radius). A review of U1 measured the same refusal at the extrude
door, on an extruded stadium whose length and width are free lengths:
any `TangentIntersection` certified over a box of width. PR 9656
(`a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door`)
gave the touch its identity zero, and on main after it both the
stadium (`a_stadiums_drawn_tangent_joints_read_stored_over_its_box`,
four stored tangents at `Sym<Interval>` over the box of `L` and `D`)
and the fillet's contact edges certify: the fillet now stops at its
finish instead.

**Neighbours, not this.** `a_fillets_spine_token_reads_alike_at_every_scalar`
pins the lantern's fillet over a box on its radius refusing on another
check (`pcurve_map_residual`).

**What a fix has to supply**: the filleted box finished over the box
(the blend face's chart junction decided closed where it closes by
construction, or its gap's enclosure kept to the box's own width under
the tolerance), or a typed reason the box lane cannot finish a fillet;
then FACELOOP's filleted-box row reads the top over the box too, and
`a_filleted_box_refuses_over_its_box_at_a_blend_faces_volume` turns
into that read.

- 2026-12-23 — **Eight more readings, all of them building** (READREACH,
  `readreach/one-view-of-ends`), in one cloud container: opt-level 1 at
  the default ε, and opt-level 2 at the default ε, 1e-6 and 1e-12, each
  with that branch's change switched off and on. Each reads
  `Ok([(Outer, [(Tangent, Stored) × 8])])`, so that change is not what
  makes it build here. Opt-level 1 was not run at 1e-6 or 1e-12. The
  branch re-cuts the pinned row to this read, as
  `a_filleted_boxs_top_reads_eight_stored_tangents_over_its_box`.
  Not measured: the hosted nightly, so what separated its reading is
  still open.
## Closed (2026-12-24)

The filleted box finishes at `Sym<Interval>` over its box, and its top reads
eight stored tangents there. FACELOOP's row reads it:
`a_filleted_boxs_top_reads_eight_stored_tangents_over_its_box`.
Measured on main `a57470f2951`, at opt-levels 0 and 2, each at ε 1e-9, 1e-6 and
1.37e-12. What closed the blend face's junction was not traced; GREEN's
`a-filleted-boxs-verdict-over-its-box-depends-on-the-machine` has the readings
over time.
