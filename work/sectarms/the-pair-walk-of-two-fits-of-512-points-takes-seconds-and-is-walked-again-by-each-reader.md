---
id: the-pair-walk-of-two-fits-of-512-points-takes-seconds-and-is-walked-again-by-each-reader
kind: issue
title: The pair walk of two spline fits of 512 points takes 20 s and ends Exhausted, and each face and reader walks the pair again
status: open
opened: 2026-12-30
priority: P2
cost: M
---

## Finding

Found by the fourth review of PR 11603, at `9c9b93fba8c`, with one
`curve_pair::meet` of two cubics interpolated through n points each of one arc,
on different points, at the default ε:

| n | time | answer |
|---|---|---|
| 128 | 0.02 s | one run |
| 256 | 0.06 s | one run |
| 512 | 20 s | refused `Exhausted` |

By reading, the two nets on one basis pass `STEP_POINTS` (4096, over
`(p + q)·(degree + 1)`, `crates/geom-brep/src/curve_pair/walk.rs`), so
`in_step_run` claims nothing and the walk goes on to spend a budget that grows
with the knot spans.

**The walk is repeated.** `check 9` reads a pair once for each face, and
in each face by each reader: the meeting itself (`LoopEdge::meeting`), the
census's reading of the run (`loop_crossing.rs` `shared_run`) and every tie of
the two (`validate.rs` `ray_pair`). A whole check takes 52 to 65 s at 512
points, and the author's case of 1536 at the least ε took 342 s.

On a plane main spends the same. A curved face spends it since PR 11603, so a
curved face with two such edges goes from quick to a minute. How many points
a fitted section edge has at most was not looked at.

## What a fix needs

- **One answer kept for each pair of edges**, for the check's readers to share.
- The cap read by the merged net's length, or two nets brought to one basis
  span by span, so that a run of two long fits is read and not walked.
