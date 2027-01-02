---
id: two-rods-touching-along-a-ruling-one-very-short-refuse-as-a-kernel-fault-since-pr-10478
kind: issue
title: Two rods touching along a ruling, one very short, are refused as a kernel fault since PR 10478: odd crossing records at a vertex pair
status: closed
opened: 2026-12-28
priority: P2
cost: M
closed: 2026-12-29
---


## What

`union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase` (`crates/editor-core/tests/union_fold_face_face_touch.rs`, slow set): the union of two rods of radius 0.5 m that touch along a line, one 1 m tall and the other 3e-5 m, both seams on the shared line, is refused with `ClassificationInvariant`, "odd number of surviving crossing records at a vertex pair". A body that built is now refused as a fault of the kernel.

Since PR 10478 (SECTARMS, "A corner is cut clear of what it is read against", `b2846c74bc9`): bisected over main's merges by the green row that found it (`work/green/main-red-two-rods-touching-along-a-ruling-are-refused-where-one-is-very-short.md`), green at `90abbea09f6`. Still red on main `8d9204a1f14` (GREEN lane B, run locally) at the default ε and at 1e-6, with the same refusal at h = 3e-5 and seam phases (0, 0); green at the least ε.

That row measured which bodies: only where both seams lie on the touching line, and only below a height of about √(2·r·ε), where the wall leaves its tangent plane by less than ε over the rod's height. At ε 1e-6 that is a rod someone could draw: refused at 1 mm and below at radius 0.5 m.

## Where to look

From that row, by reading PR 10478's diff only: a vertex pair's corners are now divided by `star::place` before they are read (`crates/topo/src/star/place.rs`; `PairStars` in `crates/topo/src/boolean/sectors.rs`), so the half-walls on the shared line may be divided otherwise, and one side's record lost.

## What would close it

The union builds again at every seam phase, at each ε. The row is pinned at the default ε and 1e-6 at main's reading (GREEN lane B, round 12); the fix takes the pin out.

## Closed (2026-12-29): a touching pair speaks for the rays that both its sectors hold

`star::place` cuts the long rod's wall at a place of its own where the walk's cut
is in doubt, here 45° off the ruling, and that cut is a valid one. It falls inside
the short rod's corner, so one more pair of sectors overlaps: the long wall's from
the cut to the ruling upward, the short one's from its rim to the ruling downward.
Each has a bound `On` the touch, and the two are opposite rays, so the sectors
overlap off the touch alone.

`recl_edges` took the long wall's `On` as its edge lying on the short wall, and
read the edge's two flanks against a sector that the edge never enters. On a tall
rod both flanks leave it to one side, and nothing comes of it. On a short one, one
flank's bend is under ε and lumps with the face, the other's is not, and the event
marks a crossing that is not there.

`recl_sectors` now keeps an `On` of a touching pair only where the other sector
holds its ray (`spoken`, `crates/topo/src/boolean/recl.rs`). Rows:
`a_short_rod_touching_another_along_a_ruling` (`sweep`), and the pin is out of
`two_rods_touching_along_a_ruling_build_at_every_seam_phase`.

Bodies of the same kind with a slanted cut refuse still, for another reason:
`work/sectarms/a-slanted-cut-over-a-rod-some-thousand-eps-tall-refuses-as-a-kernel-fault.md`.
