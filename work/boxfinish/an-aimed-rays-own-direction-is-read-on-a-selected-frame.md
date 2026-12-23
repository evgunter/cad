---
id: an-aimed-rays-own-direction-is-read-on-a-selected-frame
kind: issue
title: An aimed ray's own direction is read on a selected frame, so on a seam normal it is the hull of two frames
status: open
opened: 2026-11-23
priority: P2
cost: M
refs: [the-side-readers-ray-rides-the-body-it-reads-over-a-box]
---


Found by the review of the ray-readings unit (PR 7480).

**What is there.** `side_reader::aimed_ray` turns its ray off the
face's normal along a tangent built on `normal.orthonormal_basis()`
(`aim_turn`). That basis is a selection between two frames
(`Vec3::select` on `|n_z| − max(|n_x|, |n_y|)/2`), and an enclosure of a
normal on that seam selects the hull of both. So over a box, or at
plain `Interval`, a face whose normal sits on the seam aims a ray whose
own direction is as wide as the two frames are apart.

**What the unit did and did not do.** The unit's first form read the
loops' turn on the same basis and lost four `Interval` reads on walls
square to `(2/3, 2/3, 1/3)` (`sweep`
`review_m2_pr4_interval::fixed_interval_rotated_placement_builds_tier_valid`);
its final form reads the turn with no frame
(`solid_contain::planar_cross_dot`), so a ray CROSSING a seam face reads
it. The ray AIMED at a seam face still takes its direction from the
selection, as it did before the unit. That body reads by its other
faces' rays
(`an_aimed_ray_over_boxed_door_bodies::a_prism_with_walls_on_the_frame_seam_reads_by_its_rays_at_interval`).

**Not measured:** how wide that ray's direction is, and whether any
body's every face sits on the seam.

**What closes it.** The aimed ray's tangent taken from something the
face holds and nothing selects (its plane's stored `u_ref`), or the
seam face's ray shown to be set aside and never read wrong, with a row
at `Interval` aiming at a seam face.

## Parked on the read door (2026-12-06)

ERROR-DESIGN E12 (Ev, PR 7852): over a box a read encloses the
value's expression, and no site is re-spelled for the box's sake. This
row schedules a re-spelling, so it waits for the door and is re-judged
with it: whether the defect is still there with the door on, and
whether what remains is the door's or the site's
(`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`).

## Re-judged with the read door on (2026-12-23): still there, and the site's

`side_reader::aimed_ray` still takes its tangent from
`normal.orthonormal_basis()`. The door cannot reach it: a seam face
that nothing moves is fixed geometry, where the door is shut and the
value's interval, the hull of both frames, is the read; and where the
normal does move, a selection's value over the box is the hull of its
arms (`work/readreach/a-selections-value-over-a-box-is-the-hull-of-its-arms.md`).
The cure is not a re-spelling for a box: take the tangent from the
plane's stored `u_ref`, which nothing selects. Read from the code
(PR 9973), not measured on a body. The turn this row cites as
`planar_cross_dot` is `loop_turn`'s own arms since, still on no frame.
