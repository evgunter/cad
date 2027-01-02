---
id: a-torus-less-a-keel-along-a-meridian-refuses
kind: issue
title: A torus less a keel whose rim lies along one of its meridians refuses, on the seam and off it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 11386.

## Witness

The torus of radii 3 and 1 revolved about `y` from the circle through
`(2, 0)` and `(4, 0)`. The keel is the full revolve about `y` of the triangle
`(1, 0), (.8, .2), (.8, −.2)`, turned a quarter about `x` and moved by
`(3, 0, 0)`, so that its rim, a circle of radius 1, lies on the torus's own
meridian at `z = 0`, `x > 0`, which is its seam. Then it is turned about the
torus's axis, off the seam.

Measured on `parting/rim-on-a-seam` with main `f563aab9b1` merged in
(2027-01-02), default ε:

| Keel turned about `y` | Torus ∖ keel | Meet | Union |
|---|---|---|---|
| 0, on the seam | refuses `CoincidentWedges { fault: Overlap }` | 3 / 6 / 3, sound | 2 / 4 / 2, sound |
| 1 and π, off it | refuses `SeamRegionCoverUnresolved` | the same | the same |

Each op takes 1 to 2 s. The keel spun 0.6 about its own axis reads alike.

**A week before, the difference on the seam shipped a wrong body.** On main
`9826a08bc9` it built with 5 faces, 10 edges, 5 vertices and no edge-edge
record. Tier 3 passed it, and tier 3′ refused it with two
`UnrecordedContact { EdgeEdgeOverlap }`. The review's union did not end
either. Both are gone, by a change of main's that is not traced.

## What is left

Both refusals are typed, and the body is an ordinary one: the keel's two
cones go into the torus's material along the rim, so the rim parts into two
edges, as a rim on a ball does.

- **On the seam** the rim runs along the face's own wrap edge, a shared run
  and no crossing, and `boolean/slit.rs` `cuts` passes a shared run over.
- **Off the seam** the parting is done, and the gate refuses the torus face's
  region. `work/scalar/main-red-the-torus-less-a-full-turns-keel-is-refused-by-the-cover-census.md`
  closed the same words for a rim along a parallel, and not for this one.

## Done when

The difference builds on the seam and off it, at the torus less the keel's
Pappus volume, and passes tier 3′.
