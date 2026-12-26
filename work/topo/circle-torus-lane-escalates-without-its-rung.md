---
id: circle-torus-lane-escalates-without-its-rung
kind: issue
title: topo: four coincidence questions (circle × torus roots, tangent locus, contact, section) escalate without the rung that refused, so none can offer the tolerance a length rung gives
status: open
opened: 2026-09-30
priority: P3
cost: M
---


(TOPO, PR 3513's third fix pass: the review's m-4.)

## What

`geom_brep::curve_face::circle_torus::circle_torus_roots` returns a bare
`Indeterminate` from every rung it asks: the plane-height depth
(`circle_torus_plane_height`, `depth − charge`, a length that
passes positive), the contour residuals and side (`ρ − R`, a length
that passes either sign), the coaxial tilt and offset (lengths), and the
quartic's own rows (`circle_torus_disc`, `_shape`, `_depth`, `_odd`,
`_split`, the pole and root-slack rows), whose margins are no length the
user chose. `reduce::wall_crossing` wraps it as
`BooleanDecision::ArcTorusRoots` (`crates/topo/src/boolean/reduce.rs`),
which ends on its lever alone (`LeverPass::ByRung`,
`refusal_routes.rs`): the escalation does not say which rung refused, so
no one pass set or unit is the decision's. The raise at the plane-height
rung (`reduce::declaration_order_rows::the_circle_torus_lane_escalates_as_its_own_decision_and_no_declaration_settles_it`,
an arc `mid` under a tube's crown) is a length the user may intend, and
D4 ¶1 (i) would offer the tolerance it gives there.

## Repair shape

Carry the rung: `circle_torus_roots` returns a typed escalation (a
closed rung type, as `solid_contain::WallRootFault` carries `WallRung`),
and `wall_crossing` routes each rung to its own ending: the length rungs
sized from their own pass sets, the quartic's rows on the lever alone
(clause-(i) debt, #214), as `TorusRoots` does.

## Re-homed at TOPO's cut (2026-10-11)

Moved from TOPO to TOPOTAIL when TOPO dropped to P2 and split on its priority seam (`work/topotail/log.md`). TOPO kept the Euler surgery doors; this row is a torn-record, refusal-recourse or code-hygiene row, or a parked boolean or placement row.

- 2026-11-02 — moved from TOPOTAIL to TOPO by `git mv` when TOPOTAIL merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TOPOTAIL had fallen far under it).

## Merged from `coincidence-tangent-locus-contact-section-escalate-without-their-rung` (2026-12-24)

(TOPO, PR 3513's fourth fix pass: the coincfr3 review's Q6 style note.)

### What

Three coincidence questions end on their lever alone because their
escalation does not say which rung refused (`LeverPass::ByRung`,
`Coincide::ending` in `crates/topo/src/boolean/refusal_routes.rs`):

- `Coincide::TangentLocus`: `geom_brep::tangent_locus` returns a
  `LocusMargin` with no rung (`TangentLocusError::Escalated`), wrapped at
  `boolean::verify_tangency` (`mod.rs`, the glue door's tangency check) and at
  `insert::record_germ_dir` and `sectors::tangent_lump`;
- `Coincide::Contact`: `contact::ContactRefusal::{Escalated, Undeclared}`
  at the declared-contact verdict door (`mod.rs`, `contact_pair_verdict`'s
  caller);
- `Coincide::Section`: `join::FrameError::Escalated` at
  `join::frame_refusal`, the section pose's rows.

Each family has rungs that pass on different sets. Some may be lengths
a user intends that pass on a nonzero sign (a section pose's offset,
say), where D4 ¶1 (i) would offer the tolerance the margin gives; others
pass only at zero (the review judges the tangent locus's gap and axis
rungs pass only at zero, so "no tolerance" is right there in practice).
No rung here has been walked for its pass set yet.
Without the rung the refusal cannot tell them apart, so it offers none,
which (i) permits but does not require.

This is the same shape as `circle-torus-lane-escalates-without-its-rung`
(the circle × torus lane, `ArcTorusRoots`).

### Repair shape

Carry the rung, as `solid_contain::WallRootFault` carries `WallRung`:
each producer returns a closed rung type, and each rung ends from its
own pass set: the length rungs sized, the zero-only rungs on the lever
alone. The executed-offer census (`boolean::refusal_routes::offer_rows`)
then asks for a case per sized rung.

### Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: TangentLocus and Contact escalate only at declared-Tangent/declared-contact doors, and Section reads ParamSource coaxial evidence (the axis declaration channel); all retire at stage 4. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

### Released by INTENT stage 4 E (`intent/s4-e-glue-on-zero`) (2026-10-09)

E changes who reaches two of the three, and all three escalations still carry no rung.

- **TangentLocus** is asked at the glue door for every candidate pair, declared or not (`crates/topo/src/boolean/glue.rs:98`). The door swallows its escalation, so the pair goes unglued (`.is_ok()` at `glue.rs:120`). The rungless wraps stand at `insert.rs:2146` and `:2167`, `sectors.rs:722` and `mod.rs:5615`.
- **Contact** stands at `mod.rs:5671`.
- **Section** no longer reads `ParamSource` evidence, which E deletes. `frame_refusal` still wraps `FrameError::Escalated` as `Coincide::Section` with no rung (`crates/topo/src/boolean/join.rs:2074`).

The repair shape stands.

### Re-homed at TOPO's cut (2026-10-11)

Moved from TOPO to TOPOTAIL when TOPO dropped to P2 and split on its priority seam (`work/topotail/log.md`). TOPO kept the Euler surgery doors; this row is a torn-record, refusal-recourse or code-hygiene row, or a parked boolean or placement row.

- 2026-11-02 — moved from TOPOTAIL to TOPO by `git mv` when TOPOTAIL merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TOPOTAIL had fallen far under it).
