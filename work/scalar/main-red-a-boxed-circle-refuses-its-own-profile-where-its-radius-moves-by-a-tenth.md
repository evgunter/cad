---
id: main-red-a-boxed-circle-refuses-its-own-profile-where-its-radius-moves-by-a-tenth
kind: issue
title: main red: a circle whose radius is a box wider than a twelfth of it refuses its own profile at arc_span, since PR 10043 asks whether its two arcs lie along each other
status: closed
opened: 2026-12-23
priority: P1
cost: E
refs: [10043]
closed: 2026-12-23
pr: 10177
---


Found by BOXFINISH's boxed-loft lane, on the merge of main into PR 10049, and by its deletion lane. PR 10043 merged as
`3b9a1d506a`.

**What.** `judge_opposite` (`crates/profile/src/validate.rs`) asks every loop of two arcs whether the second lies along
the first (`seg::arcs_lie_along`). It reads the foot of the second arc's apex on the first arc's circle against that
arc's span (`arc_span`, `|q − apex| − span_chord`). A circle is stored as two half arcs with one centre and one radius. Over a box
on the radius the foot, the first apex and the span's chord each carry that radius, and the difference reads the box
several times over. So the reading straddles zero, and the loop refuses `Escalated { site: SegmentPair(0, 1), gate: ArcSpan }`.

At `f64` the answer is plain and far from the band: the foot is a diameter from the apex and the span's chord is
`√2·r`, so the margin is `(√2 − 2)·r ≈ −0.59·r`, a definite miss, and the circle validates.

**How wide a box**, measured on `profile::Step::Circle` alone at `Sym<Interval>`, radius 1 and 0.25, half-widths as a
share of the radius:

| boxed | refuses from, `3b9a1d506a` | from, its first parent |
|---|---|---|
| the radius | 0.0897 | not up to 0.95 |
| the centre, one coordinate or both | not up to 0.95 | not up to 0.95 |
| the radius and both coordinates | 0.0813 | 0.3333 (`arc_apex_identity`) |

Every wider box refuses too. Nothing refuses at a thousandth of the radius, or at 4.6 hundredths. At plain `Interval` both commits refuse alike, from a
few ε of half-width, which is not this row's.

**The rows it turns red**, all in the slow set, so no PR's gate ran them:

- `sweep::all a_boxed_plates_volume_holds_every_members_exact_volume::a_boxed_plates_volume_holds_every_members_exact_volume`:
  its holes of radius `[0.09, 0.41]`, `[0.01, 0.49]`, `[0.17, 0.25]` and `[0.0005, 0.02]` refuse at `ArcSpan`.
- `sweep::all an_aimed_ray_over_boxed_door_bodies::the_circle_verbs_disc_of_boxed_radius_is_admitted_and_read`:
  the disc refuses at `ArcSpan` at ±0.1.
- `editor-core::all m10_3_driver_interval::the_two_parameter_drive_certifies_the_plate_whole_and_accounts_for_all_of_it`:
  12 leaves and 11 splits for one leaf. Bisected to this merge by the deletion lane (`c4b89c63e7`, the merge before, passes). Its hole is
  0.25 in radius over ±0.16, 0.64 of it. That it is the same `ArcSpan` reading is inferred from the first row, whose hole is the same
  circle; it was not read off the drive.

The first two are red with main `97d439353e` merged into PR 10049, and were green there with main at `96df2b587`; the
width scan is what ties them to `3b9a1d506a`: the same circle, the same gate, and widths past the one where it starts.

**What closes it, read and not built.** The question needs no margin where the two arcs turn the same way, and each arc
holds its turn (`ArcGeom::turn`). The loop runs `a → b` along one arc and `b → a` along the other. An arc lies wholly on one side of its
chord, the right of it where it turns counterclockwise. So two arcs of one turn lie on opposite sides of the one chord and meet only at its ends, and `segment_straightness` has
already held each apex past the band from it. `arcs_lie_along` can answer `false` there before it reads a foot. Two arcs that run
one along the other turn opposite ways, and are asked as they are now. It holds for any lens and not only for one circle, and asks
nothing about two carriers being one.

## Closed by PR 10177 (2026-12-23)

As the row proposed: `arcs_lie_along` answers `false` where the two arcs turn
the same way, before it reads a foot. Rows: `seg::pair_contact_tests`
`two_halves_of_a_disc_are_apart_over_a_box_of_radii` (0.55 ± 0 to 0.5) and
`two_arcs_lie_along_each_other_by_their_middles`, which holds that the disc
asks nothing. The drive's cause, which the row inferred, is confirmed: it
certifies the plate whole with this change alone. So does a fourth slow row
turn green, `editor-core`
`m10_6_clearance_assertion_interval::scopes_that_meet_are_within_any_upper_bound_over_a_box`.

Two arcs that bow to one side are asked as before. Over a box a crescent
gives out: with the outer arc a half turn of radius 0.55 and the inner a
quarter turn, from ±0.12 at plain `Interval`.
