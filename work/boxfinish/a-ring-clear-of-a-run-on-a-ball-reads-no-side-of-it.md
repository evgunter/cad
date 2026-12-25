---
id: a-ring-clear-of-a-run-on-a-ball-reads-no-side-of-it
kind: issue
title: A ring on a ball that is clear of the run beside it reads no side of it, so a tube through a ball refuses under some corners of its sketch
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**Found** driving bored square tubes through a ball, on main at 838908d89d and with PR 11156 and PR 11167.

**The document (ball 32).** The unit ball at the origin, its poles on `z`. A tube along `x` from -3 to 3, square, of half width 0.21493150007761103, with a square bore of half width 0.049596587968348836, both centred on `y` = 0.07693879425916597, `z` = -0.10678091399722386. `ball ∖ tube`,
18 segments, `f64`, default ε. The corner of its square that each profile starts at, counted from the least `y` and `z` counterclockwise, decides:

| outer, bore | main | with the two PRs |
|---|---|---|
| 0, 0 | refuses | refuses |
| 2, 3 | builds | refuses |
| 3, 2 | builds | builds |

So main refuses at one pair of starting corners, and the two PRs there and at one more: that one is what they cost here. Each refusal is `RingHomingAmbiguous`. Of drawn orders of the segments some refuse and some build, at each of the three.

**Which ring** (traced for 2, 3). The square that the tube cuts in the ball's far side, at `x` < 0: four vertices, `(-0.9367, -0.1380, -0.3217)`, `(-0.9007, 0.2919, -0.3217)`, `(-0.9503, 0.2919, 0.1082)`, `(-0.9845, -0.1380, 0.1082)`, with its last segment joined.
The run is on the near side: it goes round part of the square at `x` > 0 and along the seam to both poles and back. **The ring is nowhere near it.** `path_ring_side` offers paths from the ring's points to points outside the new face, and every one of them, detours included, lands in the zero band, so
`rehome_rings` reads `Undecided` and refuses. No segment is still to be joined to the ring, so no partner says its side (`a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments` is that case).

**Likely, not traced**: the two squares are mirror images in `x` = 0, and the run goes through both poles. So every vertex of the ring shares its height with a vertex of the run, and a path along a parallel or a meridian meets the run at a vertex or along an edge.

**What an answer could rest on**: a path from a point of the ring at another height than any vertex of the run. Not tried. Such points are those between the ring's vertices, such as the middles of its edges, as `path_island_winding_closed_by` aims at a run's edges and `fate::rehome` reads a ring's.

**Done when** the three pairs of corners build one body.
