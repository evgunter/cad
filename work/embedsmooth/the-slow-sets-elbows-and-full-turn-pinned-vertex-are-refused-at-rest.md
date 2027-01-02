---
id: the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest
kind: issue
title: The slow set's circle elbows and full-turn pinned vertex have rims whose crossings are unread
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

- `a_full_turns_pinned_vertex_builds`
- `a_tilted_circle_elbow_just_clear_of_its_tangent_builds`,
  first at tilt 0, turn 0.1, d 3e-7
- `a_circle_elbows_pinched_wall_is_embedded`, because none of
  its 21 elbows builds
- `an_elbow_reads_alike_from_every_spelling`, first at tilt
  0.3, axis 1.001, turn 0.1

The gate's slow-set job on PR 9707 while it carried the refusal (job
156463383003) shows the four.
The mesh row `trimmed::collapsed_rows::a_collapsed_side_walls_samples_stay_under_their_certificates`
(`crates/mesh/src/trimmed_collapsed_rows.rs`) refuses the same way in
the budget-meter job (job 156463382880): its class holds a corner pinned
through three sections at v-degree 2, the apex of
`the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`.

**Why, so far** (prints of each undecided edge's arm, local, at the
default ε). The full turn's pinned vertex reads no crossing arm on any of
its four arc rims. Two of them read one since a vanishing ruling's factor
is divided out; the other two are
`a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner`. The elbow rows are not that: all but a few
of their undecided arc rims read an arm, so there it is the sine that is
undecided. An elbow just clear of its tangent has rims whose reading is
in band or unsettled near the touch, as the rows' own doc says, which
was harmless while such an edge stood unmarked. Which of the two each
elbow is was not established.

**Done when** each row is diagnosed: it reads and builds, or its
expected outcome is restated with the reason (an in-band crossing
refuses).

## 2026-12-25: one elbow is decided now, and its row still expects a build

Found by LOFTMATCH (PR 10577). On plain main at `ec1128c116`, default eps
(run 51712085198), `an_elbow_reads_alike_from_every_spelling` fails at tilt
0.3, axis at 1.001, turn 0.4, start 0, bulge 1: the loft refuses
`MixedDihedral` on both rims. The row expects that refusal at the least eps
alone, and at the default eps a crease that stays undecided and builds. So
the contact reader now decides at the default eps the turn that the row's
own doc measured, to -0.048 near the axis. The other spellings after the
first were not run. It passed on PR 10577's branch over main at
`0dacb05a92`, so what moved it is between the two.

Every spelling refuses alike at 1e-9 and at the least eps. At 1e-6 the turn
is still undecided and every spelling builds, so the row's `fine` condition
stays, and now reads eps ≤ 1e-9.

## Read 2026-12-26 (nothing run)

Do the rows still expect what is said above? Not the elbows. In
`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`, `an_elbow_reads_alike_from_every_spelling` now
says every spelling builds, and the pose turned 0.4 about the axis at 1.001 (sine -0.048) is one of three
whose rim is parted where the sine changes sign. `a_circle_elbows_pinched_wall_is_embedded` now asks all 36
elbows and says every one builds. So the 2026-12-25 section's `MixedDihedral` refusal, and the "21 elbows"
above, describe the rows as they were before the rims were parted. The door's comment on
`a_tilted_circle_elbow_just_clear_of_its_tangent_builds` still says that in-band or unsettled readings near
the touch "decide nothing", so an elbow with an unread rim likely still stands unmarked, and the four rows
need asking again with the refusal patch before any elbow is diagnosed.

## 2026-12-26: the full turn is done, and the elbows stand

Measured on `embedsmooth/pinned-neighbours` with the refusal applied, at `f64`
and the default ε. `a_full_turns_pinned_vertex_builds` builds, now that the
tangent held at its vertex is held as one point. So does
`an_elbow_whose_planes_meet_outside_the_circle_builds_from_any_start`.
`a_tilted_circle_elbow_just_clear_of_its_tangent_builds` (first at tilt 0,
turn 0.1, d 3e-7) and `a_circle_elbows_pinched_wall_is_embedded` still refuse,
each on two rims, whose reading is `WedgeChartRead::Span` in an enclosure from
-3.6e28 up: no turn bound. No corner of theirs is pinned.

## 2026-12-29: run again with the refusal on

Three of the four slow rows are red at 1e-9, 1e-6 and 1.37e-12, and so is the
mesh row (run at 1e-9). `an_elbow_reads_alike_from_every_spelling` is red at
1e-6 alone. At 1e-9 the elbows and the full turn end at the turn bound's cap
`wedge_span_halvings` (6). The count is on
`an-unread-edge-is-left-unmarked-not-refused-at-rest`.
