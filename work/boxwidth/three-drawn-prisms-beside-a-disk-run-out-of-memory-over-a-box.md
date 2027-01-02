---
id: three-drawn-prisms-beside-a-disk-run-out-of-memory-over-a-box
kind: issue
title: Two prisms and a rod, one side of a prism moved over a box, run a one-node drive past 4.5 GB
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Three of 360 drawn documents end with a failed allocation under a limit of 4.5 GB on the address space, at `Sym<Interval>`,
opt-level 1, ε 1e-9, six leaves at the most (main `f31636a283`, 2026-12-29). Each has two prisms and a rod along z, and `t` is added
to some corners' x. Heights and bases are given as `h @ z`.

| operation | first | second | rod | `t` |
|---|---|---|---|---|
| ∪ | rectangle (3, 0) to (5, 0.5), 1 @ 0 | triangle (0+t, 2), (0.5, 2), (0.5, 2.5), 2 @ 0 | centre (0, 1), radius 1, 1 @ 0 | −0.099 ± 0.11 |
| ∩ | rectangle (3, 3) to (3.5, 3.5), 1 @ 0.5 | triangle (1+t, 1), (1.5, 1), (1.5, 2), 1 @ 0.5 | centre (1, 0), radius 1, 1 @ 0.5 | 0.27 ± 0.3 |
| first − the others | rectangle (0, 2) to (1, 3), 1 @ 0.5 | rectangle (3+t, 3) to (5+t, 4), 2 @ 0.5 | centre (3, 3), radius 1, 1 @ 0 | 0.45 ± 0.3 |

In the first two a corner slides past the point where the rod's circle touches the line of a prism's side.

**It is one search, and the exact forms it builds for each piece**, and not the number of leaves. `reduce::curved_face_arm` asks
`carrier_touch::off_face`, whose `Walk::clusters` halves the edge's span and reads each piece's ball against the face
(`ball_off_face`, `gap_clears`), until `bisect::PIECE_BUDGET` (4,096) is spent. Of 19 busy stack samples of the third document's one
leaf 18 stand there, 15 of them in the symbolic forms and their `gcd`.

| document | leaves | peak | calls of `off_face` | of `ball_off_face` |
|---|---|---|---|---|
| ∪ | 6 | 4.9 GB | 17 | 8,370 |
| ∩ | 6 | 6.0 GB | 5 | 12,293 |
| first − the others | 1 | 3.4 GB | 1 | 4,097 |
| the same | 6 | 7.9 GB | not counted | not counted |

So a spent walk costs up to 0.8 MB a piece. Given the memory each document ends, in 1.5 to 3.5 minutes, with every leaf refused on the
leaf budget. `a-run-between-two-ends-is-halved-over-a-box-until-memory-runs-out` is the same fault in other walks. Not checked: that the
pieces stay open for the box's width and not for their own, as that row found of its walks.

**Done** when the three end within 1 GB, refused or not.
