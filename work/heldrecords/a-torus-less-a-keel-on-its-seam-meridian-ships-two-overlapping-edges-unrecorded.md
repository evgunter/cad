---
id: a-torus-less-a-keel-on-its-seam-meridian-ships-two-overlapping-edges-unrecorded
kind: issue
title: A torus less a keel whose rim runs along its seam meridian builds with the rim lying on the seam's edges and no record of it, and tier 3′ refuses it
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the review of PR 11386, and reproduced on `parting/rim-on-a-seam`
(main `9916f45400` merged in), default ε, dev profile.

## Witness

The torus of radii 3 and 1 revolved about `y` from the circle through
`(2, 0)` and `(4, 0)`. The keel is the full revolve about `y` of the triangle
`(1, 0), (.8, .2), (.8, −.2)`, turned a quarter about `x` and moved by
`(3, 0, 0)`, so that its rim, a circle of radius 1, lies on the torus's own
meridian at `z = 0`, `x > 0`, which is its seam.

| Keel's spin about its own axis | Torus ∖ keel (faces / edges / vertices) | Tier 3 | Tier 3′ |
|---|---|---|---|
| 0 | 5 / 10 / 5, no edge-edge record | passes | `UnrecordedContact { EdgeEdgeOverlap }`, at least two |
| 0.6 | 5 / 10 / 5, no edge-edge record | passes | the same |

The meet builds at 3 / 6 / 3 and passes both tiers, in 114 s and 200 s.
The union did not end within the time that it was given: the review gave it
minutes. That may be a defect of its own.

**The seam is what does it.** With the keel turned 1 rad about the torus's
axis, or half a turn, its rim lies on no edge of the torus. The difference
then refuses `SeamRegionCoverUnresolved`, which is
`work/green/main-red-the-torus-less-a-full-turns-keel-is-refused-by-the-cover-census.md`,
and ships nothing.

## Where

Not traced. The rim runs along the face's own wrap edge, so what the sweep
finds is a shared run and no crossing. `boolean/slit.rs` `cuts` passes a
shared run over (`EdgeInFaceGap::Overlap`) on the ground that a record names
the boundary edge's end where the rim leaves it. This rim never leaves it.

## Done when

The difference passes tier 3′ on its own records, or refuses typed; and the
union ends.
