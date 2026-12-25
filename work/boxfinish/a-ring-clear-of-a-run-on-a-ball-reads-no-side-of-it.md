---
id: a-ring-clear-of-a-run-on-a-ball-reads-no-side-of-it
kind: issue
title: A ring on a ball that is clear of the run beside it reads no side of it, so a tube through a ball refuses under some corners of its sketch
status: closed
closed: 2026-12-25
opened: 2026-12-25
priority: P1
cost: M
---

**Closed** (2026-12-25). Where no path from the ring says its side and no
segment is still to be joined to it, the new face is asked whether it holds
the ring's points (`ring_in_face`, `crates/topo/src/chord_join.rs`, by
`contain::placement_on_carrier`), which needs no point outside it. Ball 32 at
three pairs of corners, `bored/8` and `bored/43` are rows, in every turn of
the join's list both ways
(`a_bored_prism_meets_a_round_body_in_every_order`). The other five tubes
build with the operands either way round, as on main.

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
The run is on the near side: it goes round part of the square at `x` > 0 and along the seam to both poles and back. **The ring is nowhere near it.** No segment is still to be joined to the ring, so no partner says its side
(`a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments` is that case).

**Why nothing is read.** `path_ring_side` runs a path from the ring to a point outside the new face, and takes those points from the old face's outer loop. The join has just walled off the whole ball, seam and poles, and what is left as the old face is the small piece beside the seam that the tube comes through.
Every vertex of its outline stands where the run does. So a path ends on the run, reads in the zero band, and says nothing, whatever point of the ring it starts at. Reading the ring from the middles of its edges as well changed nothing, on ball 32 and on the six documents below.

**Plain tubes do it too.** Six of the review's `bored` documents (`review/join-order` at 405ff28b82), a bored prism against a ball or a cylinder: 8, 43, 107, 307, 317, 383. Main builds each with the operands either way round. With PR 11156 and PR 11167, 43 refuses with the round body first, the others with
the tube first, in union, common and difference. Of 40 drawn orders of each operation, between 1 and 13 refuse, and none builds a body that differs in its counts. `bored/8`: a triangle of radius 0.2 about `z` = 0.7 against the unit ball about `z` = 1, `x` from -2 to 2, its bore half that.

**Done when** the three pairs of corners, and the six tubes, build one body in every order drawn.
