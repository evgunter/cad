---
id: an-edge-standing-on-an-elliptic-wall-refuses-at-1e-6-where-a-round-one-builds
kind: issue
title: An edge that stands on or crosses an elliptic wall refuses undecided at ε 1e-6 where the round twin builds
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Two refusals of all four Booleans of a leaned post and a drill, at ε 1e-6,
where the round twin (the post's section made a circle) builds. Found by the
review of the elliptic crossings (branch `lathe/review-b`,
`review-b/review_b_bodies.rs`, `bodies`; `RB_SEED`, `RB_ONLY` and `RB_ROUND`
pick the pose and its twin).

**1. An end arc of the drill stands on the post's wall.** It refuses as
"whether an edge leaves a curved face steeply enough against its bend is
undecided". `h` is the post's half width along the axes' common
perpendicular, and
the drill's axis passes at the gap `h`, so that it runs along the wall:

| seed, case | post's axes | drill's axes | `h` | drill's half width | angle | drill long | slid along |
|---|---|---|---|---|---|---|---|
| 5, 3 | 8 : 1 | 1.2 : 1 | 0.125 | 1.6 `h` | 2.236 | 1.055 | −0.705 |
| 5, 9 | 1.5 : 1 | round | 0.667 | 1.6 `h` | 1.850 | 2.472 | 0.962 |
| 5, 21 | 1.05 : 1 | 2 : 1 | 0.952 | 0.4 `h` | 2.728 | 1.864 | 0.807 |

At 1e-9 the first builds three of its four and the second its meet and its
union, each measuring right, and the third refuses as well.

**2. A section runs across a face.** The post 3 : 1, a drill of 0.8 `h`
through its axis, 29 long: "where a section runs across a face is undecided:
3.8366e-6". Not tried at 1e-9.

Neither cause is read. The first place to look is the lever about a point of
the wall (`bend_radius_about`, `crates/geom-brep/src/elliptic_wall.rs`): it is
the bend's radius there over `1 + πk/4`, `k = a/b − b/a`, seven times under it
at 8 : 1, and a margin levered by it shrinks as much. It can't be the whole
cause: at 1.05 : 1 it takes 7 % off.

## Done when

Each pose builds at 1e-6 in all four, as a row against the closed volumes, or
the row says what of the pose the band can't tell.
