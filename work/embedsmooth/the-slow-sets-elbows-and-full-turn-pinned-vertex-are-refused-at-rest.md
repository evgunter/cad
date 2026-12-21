---
id: the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest
kind: issue
title: The slow set's circle elbows and full-turn pinned vertex are refused at rest, their rims' crossings unread
status: open
opened: 2026-12-21
priority: P1
cost: M
---


**What happens.** With an unread edge refused at rest (the refusal
kept as a patch by `an-unread-edge-is-left-unmarked-not-refused-at-rest`), four
slow-set rows in `crates/sweep/tests/pinned_corners_at_the_loft_door.rs`
go red at the default ε. Each loft refuses `NotFinished` with
`SliverDihedral { check: Span }` on its rims (`contact_crossing`, margin
`Invalid`):

- `a_full_turns_pinned_vertex_builds` (`:89`)
- `a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns`
  (`:745`), first at tilt 0, turn 0.1, d 3e-7
- `a_circle_elbows_pinched_wall_is_embedded` (`:790`), because none of
  its 21 elbows builds
- `an_elbow_reads_alike_from_every_spelling` (`:869`), first at tilt
  0.3, axis 1.001, turn 0.1

The gate's slow-set job on PR 9707 while it carried the refusal (job
156463383003) shows the four.
The mesh row `trimmed::collapsed_rows::a_collapsed_side_walls_samples_stay_under_their_certificates`
(`crates/mesh/src/trimmed_collapsed_rows.rs:143`) refuses the same way in
the budget-meter job (job 156463382880): its class holds a corner pinned
through three sections at v-degree 2, the apex of
`the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`.

**Why, so far.** These rows were not probed with prints. The elbow rows'
own doc names one cause: an elbow just clear of its tangent has rims
whose reading is in band or unsettled near the touch, and that reading
"decides nothing". This was harmless while such an edge stood unmarked,
and is a refusal now. The full turn's pinned vertex and the elbows'
pinched walls are collapsed sides, so the unread arm of
`a-ruled-walls-collapsed-corner-reads-no-crossing-arm` and
`the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex` may
be the cause instead. Which one applies to each row is not established.

**Done when** each row is diagnosed: it reads and builds, or its
expected outcome is restated with the reason (an in-band crossing
refuses).

