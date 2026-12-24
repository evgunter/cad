---
id: doors-that-keep-only-a-wedge-escalations-margin-tell-an-uncarried-span-as-in-band
kind: issue
title: Doors that keep only a wedge escalation's margin tell a span the walk did not carry as a margin in the band
status: open
priority: P2
opened: 2026-12-24
---

An edge's wedge that its stations agree on and no bound carries between them
escalates at `WedgeRung::Span`: a limit of the kernel, or a cap of the walk's
that ran out (`WedgeEscalation::ran_out`). Doors that keep the escalation, or
that map the rung, say so. These keep its margin alone, which is the span's
slack and is usually far below zero, and end it on a lever of the geometry:

- `topo/src/attach.rs`, `describe_at_rest`, and `step-import/src/adopt.rs`,
  `must_carry_rung`: `EulerOpError::RestJoinUndecided`, "so the faces meet
  clearly smoothly or clearly at a corner";
- `topo/src/shell.rs`, `rim_seam_refusal`: `ShellError::Escalated`, which asks
  about the thin solid's walls;
- `topo/src/offset_restate.rs`, `pair_refusal`: `ReplaceFaceError::Escalated`,
  standing `Refusal::Margin`.

Three read the rung and lose the cap:

- `sweep/src/blend/surgery.rs`'s contact edge:
  `BlendError::Escalated { decision: ContactSpan }` ends on "no way through
  yet" where a cap ran out. `BlendDecision` has one variant for each predicate,
  so it cannot hold a token, and the error needs a place for one;
- `topo/src/rim_wedge.rs`'s `RimRouting::ChartUnread` takes a span with an
  image and a normal not read, and the Boolean refuses all three as
  `BooleanError::TangencyUnsupported`, a construction not written;
- `sweep/src/loft.rs`'s `hinge_at_rest`, `LoftError::StackingEscalated`: its
  two planes are read by an identity, so no input reaches a span there.

Found by reading every `InBand(escalation)` arm that takes `escalation.diag()`.
No body is known that reaches any of them at the span, so this is P2 until one
is. A door here re-describes
a join that was built smooth, and the span of a smooth join reads no cap.

**Done when** each of them says a span not carried as what it is, a limit or a
cap that ran out, and none ends it on a lever of the geometry.
