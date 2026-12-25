---
id: a-half-donut-cut-by-a-ball-is-refused-on-departure-at-its-section
kind: issue
title: A half donut cut by a ball is refused uncertified on Departure where its torus face meets the ball's along their section
status: open
opened: 2026-12-25
priority: P1
---

## Finding

A body that builds and passes tier 3 is refused by the embedding question. The
body is a half donut (tube 0.2 about a ring of 0.6, revolved through half a
turn about `y`) ∩ the ball of radius 1/2 at `moved_ball` in
`crates/sweep/tests/germ_sphere_torus_placements.rs`. It has three faces: one
of the donut, one of the ball, and a cap. The donut's face and the ball's meet
along one spline, which leaves the cap's line `u = 0` and comes back to it.

`clearance::embedded` on all three faces, budget `1 << 16` pairs, one box,
`topo` at opt 1, held values not derived a second time, on main `96c18da9ffd` with
`clearance::past_line` as mended by the change that files this row:

| ε | The half donut turned about `y` by | Verdict | Splits |
|---|---|---|---|
| 1e-9 | 0 | `Uncertified`, `Departure`, shared the section, spent 40 | 1,344 |
| 1e-6 | 0 | the same | 3,511 |
| 1e-9 | 0.15 | the same | 1,087 |

The whole donut ∩ the same ball is `Embedded`, at 1e-9 and at 1e-6, though its
torus faces and the ball's also meet along that section.

**It is not the reading of the face's extent.** The spline is stored ending past
`u = 0` at both its ends. With the extent left at the stored bound, `-2.99e-12`,
the first line of the table is refused in the same way, after 1,923 splits; the
table is with it read at the line, 0.

Not traced: at which cell of the section the departure is refused, and whether
it is at the corner that the section shares with the cap. No row holds the
refusal.

## Done when

The body is `Embedded`, or the refusal is shown to be owed. Then the half donut
in `a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`
is asked its embedding too, and not only its extent.
