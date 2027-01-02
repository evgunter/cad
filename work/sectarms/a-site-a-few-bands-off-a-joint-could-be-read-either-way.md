---
id: a-site-a-few-bands-off-a-joint-could-be-read-either-way
kind: issue
title: A brick edge 1 to 10 ε off a closed wall's seam refuses, where main built it on one side
status: closed
opened: 2026-12-29
priority: P1
closed: 2026-12-29
---

## What

A brick's edge that meets a closed spline wall between 1 and 10 ε from the
wall's seam refuses in the intersection, the difference and the union
(`SectionSiteRead::SiteAtJoint`; held by
`a_pocket_cornered_in_the_band_of_the_seam_refuses`,
`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`). Whether the
corner stands at the joint is not decided there, and which arc its germ rides
turns on it.

**On one side this takes an answer away.** Before the joint was listed
(PR 12075), all three operations built with the corner on the seam's `+` side,
rightly. The brick is `[0.5, 1.5] × [d, 0.17] × [0.3, 0.6]`, the section then
stays on that side, and nothing asked where the corner stood to the seam. At
ε 1e-6, from the PR's review:

| `d` | intersection's volume | faces, edges, vertices: `∩`, `−`, `∪` |
|---|---|---|
| 1.5 ε | 0.025257515 | 6 12 8, 9 18 12, 9 18 12 |
| 5 ε | 0.025256990 | the same |
| 9 ε | 0.025256390 | the same |

Each is the closed form to the digit. On the `-` side, where the section runs
across the seam a few ε from the corner, they refused then too.

## How it closed

The corner is asked whether it coincides with its own place on the arc that
its germ leaves the joint along, and not which side of the joint it is on.

- **Where the section leaves away from the seam, and the corner is within 10 ε
  of the joint,** the corner lies on that arc, whether it is the joint or a
  point beside it: one body, and it builds. That holds on the seam's `+` side
  and, mirrored, on its `-` side
  (`a_pocket_cornered_in_the_band_of_the_seam_builds_from_its_corner` and its
  low side's, `crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`).
  The band is one round the joint, and a slanted section's joint stands
  further off than the seam: such a corner still refuses where it is more than
  10 ε from the joint and both arcs' boxes hold it
  (`a-slanted-section-refuses-between-its-joints-band-and-its-arcs-boxes`).
- **Where it runs over the seam to the corner** the corner stands past that
  arc's end. The joint is then either the corner's own vertex or one more, a
  few ε from it, and the operation refuses by the distance between the two
  (`a_pocket_run_over_the_seam_into_the_band_of_it_refuses`).

The joint stands in the band of the brick's own face there, which places it
neither in nor out. Its placement is asked for only where a chord ends at the
joint or runs through it (`boolean::node::refuse_wanted`).

A notch through the wall's rim and a half ball's flat face, as near the seam,
refuse by other names
(`a-corner-on-a-closed-walls-rim-or-a-half-balls-flat-face-in-the-band-of-its-seam-refuses`).
