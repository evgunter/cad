---
id: a-lines-cone-graze-divides-by-the-vertexs-distance-which-reads-zero-through-the-apex
kind: issue
title: line_cone_read's graze bound divides by |q(vertex)|, zero for a segment on a line through the cone's apex: f64 decides through +inf, the box scalars read Invalid
status: closed
opened: 2026-12-06
closed: 2027-01-02
priority: P2
cost: E
---



Found by BOXFINISH's pose-rate sweep (`boxfinish/pose-rate`; the class
is a quotient by a quantity that reads exactly zero for ordinary
geometry, feeding a margin). Read from code, not run.

**The fact.** `crates/geom-brep/src/curve_face/pose.rs`,
`line_cone_read`, the depth-Zero (graze) arm: `above =
qv.min(disc_bound / (a2.abs() * sin.min(cos) * qv))` with `qv =
|q(vertex)|`, decided as `curve_face_pose_cone_graze`. Where the line
runs through the cone's apex (not along a generator) and its segment
stops short of the apex, `near_apex` reads the clamped foot Positive,
`Q = A·(t − t_apex)²` makes the depth read Zero, and the vertex is the
apex, so `qv` is exactly 0 for exact inputs (e.g. apex at the origin,
line from (3, 0, 4) along (−0.6, 0, −0.8)).

- `f64`: `x/0 = +inf`, `min(0, inf) = 0`, and the graze decides Zero
  (confirmed) through an infinity; with `disc_bound` also 0 it is NaN
  and refuses InBand.
- `Interval`: `/[0, 0]` is Invalid: an InBand refusal and a logged
  escalation where `f64` confirmed. The lanes log different decisions.

**Unverified neighbour, same module family:**
`curve_face/conic_quadric.rs`, `apex_spread_bound` (reached from
`conic_apex`, `curve_face_pose_conic_apex_spread`), divides by `g0 =
|G(0)|`, which reads zero where `F` vanishes past second order at the
apex. Both lanes refuse there, through different rungs (`f64` Meter on
an unbounded spread, `Interval` InBand on an Invalid select).

**What done looks like.** The bound is read without the quotient (both
terms of the `min` multiplied through by `qv`, which is free to scale a
margin it does not make zero), or the arm says what it holds at the
apex. A row with a segment on a line through the apex, at `f64` and
`Interval`, that logs the same decision at both. Pattern for the fix:
`curve_pair/pose.rs` `route`'s parallel margin (`boxfinish/pose-rate`).

## Closed (2027-01-02)

The graze's bound is gone with its quotient. The depth is the residual itself at
a vertex on the run, so its zero is a touch and nothing is asked of it again. It
is divided by the cone's factor at the run's nearest point to the vertex, which
the apex's rung has shown to stand off the apex. The neighbour named above,
`conic_quadric.rs`'s `apex_spread_bound`, is not touched.
