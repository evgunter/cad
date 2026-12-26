---
id: a-whole-turn-circle-cap-refuses-corrupt-loop-over-a-box-where-f64-answers
kind: issue
title: Point containment refuses a face bounded by one whole-turn circle as CorruptLoop over a box, where the same body answers at f64
status: open
opened: 2026-11-15
priority: P2
cost: M
---


Filed by the BOXFINISH orchestrator from the review of PR 6979 (the
curved edge's straddle). Reported by the reviewer as out of its fence
and `unsure` whether the behaviour is intended; not re-measured by the
orchestrator.

**What the review measured.** Bodies built through the public Euler
doors over a parameter box (a cylinder with a boxed radius or height, a
cone frustum with its apex or top boxed, a sphere cap with its radius
or plane boxed; boxes 1e-7 to 0.1; ε 1e-9) close each cap on ONE
whole-turn circle. For a ray or a point query that reaches such a cap,
`containment::loop_points` refuses
`Limit(Loop(CorruptLoop))` ("a whole-turn scaffold circle"), so the
cap's own trim (`point_in_face`) never runs over a box. Over 24,000 of
the review's seam-adjacent rays end there. At `f64` the same bodies
answer through `point_in_solid`.

**Why it is filed.**
- The name says the body is corrupt, and it is not: the body is valid
  and reads at `f64`
  (`work/onecopy/a-lone-loop-refuses-under-a-corruption-name.md` was
  the same shape for a lone loop).
- It hides what stands behind it. PR 6979's rule for a curved edge's
  straddle over a box is never exercised on a buildable body, because
  this refusal comes first: with that rule's gates opened by mutation,
  no row and no probe reads a wrong side. The first unit that lets a
  whole-turn cap be read over a box removes the refusal that today
  holds those rays.

**Not established:** whether a whole-turn circle is refused on purpose
over a box (no seam vertex to start the walk from at an enclosure), and
which shipped documents reach it. A two-half-arc cap, the shape the
sweep doors build, does not build by hand over a box (`mef` refuses its
`EndpointEnd` certification on the boxed radius), so the review could
not compare.

**Where to look:** `crates/topo/src/containment.rs`
`loop_points`; the review's probes, `crates/topo/tests/review_curved_straddle_probes.rs`
on branch `boxfinish/review-curved-straddle` (commit `ec9035f4`).

## Evidence from check 9's ring-pair arm (RESTFRONT, PR 9509's fix pass, 2026-12-17)

The same refusal stands at `f64` on a plane, through tier 3's check 9.
`contain::loop_placement` against a ring that is one whole-turn circle
on one vertex (what `test_support_fixtures::plant_disc_face` mints)
refuses `ContainError::LoopUnreadable` (the in-plane walk's
`CorruptLoop`). Check 9's ring-pair nesting arm (`validate.rs`
`ring_pair_nesting`) reads each ring against the other, so a valid
pair whose boxes meet, a triangle ring and such a disc beside it,
refuses `RingPairNestingUndecided` at `validate`:
`validate::tests::check_9_reads_a_whole_turn_disc_ring_against_another_ring`
pins it. A disc nested in the triangle is still refused definitely,
from the disc's own vertex. Lifting the refusal for such a loop turns
that row's second half from an undecided refusal into a pass.

## Read 2026-12-26 (nothing run)

- The refusal is no longer where the row points. `containment.rs` has no
  `loop_points` and no "whole-turn scaffold circle" text. A loop is built by
  `containment::carrier_loop`, where a circle goes through `ConicArc::of`, and
  the refusals left for a conic are `WoundPastPeriod` (as `CorruptLoop`) and
  an escalated span.
- The planar case of 2026-12-17 has moved.
  `check_9_reads_a_whole_turn_disc_ring_against_another_ring` now asserts that
  the disc beside the triangle "is read as its circle and passes".
- For the box, `solid_contain.rs` has a row that asks boxed points of
  `seamless_drum`, whose caps are each one whole-turn circle:
  `a_boxed_query_of_a_drum_answers_as_its_points`. The drum's radius and height
  go in as fixed values there; a boxed radius was not looked for.
- So the row is likely answered. Next step: a cap with a boxed radius asked
  through `point_in_solid`; close the row if it answers.

## Second read 2026-12-26 (nothing run)

- Left open: it needs a run. `containment::carrier_loop` has no refusal for a
  whole-turn circle as such; `ConicArc::read` refuses `WoundPastPeriod` only
  on a turn read definitely over, and takes `Turn::Whole` as an arc.
- `a_boxed_query_of_a_drum_answers_as_its_points` does not cover the claim: its
  radius and height are fixed, and its `row` helper skips every query the box
  leaves unread and asks only that one of 60 is certified.
- The bodies this row names (boxed radius, height, apex) are built in
  `boxed_revolved_bodies_read_what_their_members_read.rs` and
  `an_aimed_ray_beside_a_boxed_cylinders_moving_rim.rs` (`crates/topo/tests`).
  Both still say that the caps refuse `CorruptLoop` and that their rows are
  tripwires for the day they read. To close: count the answers there that need
  a cap's crossing, and correct those two comments if there are any.
