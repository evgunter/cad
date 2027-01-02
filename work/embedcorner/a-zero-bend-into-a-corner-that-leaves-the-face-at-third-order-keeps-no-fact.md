---
id: a-zero-bend-into-a-corner-that-leaves-the-face-at-third-order-keeps-no-fact
kind: issue
title: Tier 3 reads an edge whose bend at a vertex reads Zero at both bounds as lying along the face, and keeps no fact and refuses nothing, also where the edge only matches the face's curvature and leaves it at third order
status: open
opened: 2026-12-27
priority: P2
cost: M
design: true
refs: [a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path]
---


## Finding

Raised by both reviews of `embedcorner/line-arc-tangent` (PR 11495: R1 MINOR-2, R2 NOTE-1). The PR's
`IntoCorner` fact (`tied_vertex.rs`) refuses a bend that is undecided in the band, as Ev ruled on PR 9070 ("A bend
inside the band refuses, naming the contact"). It reads a bend that is **Zero** at both bounds as "lies along the
face", keeps no fact and refuses nothing. That is main's behaviour, unchanged by the PR.

Zero at second order holds for two kinds of edge:

- one that lies **on** the face's carrier (a line on a plane, a ruling on a cylinder, a circle of a sphere). This is
  the coincidence that DESIGN `[topology.tiers]` item 3 excepts;
- one that only **matches** the face's normal curvature and leaves it at third order (a circle osculating a torus's
  normal section, a zero-curvature spline). That is not jet-determinate at the orders read. It passes tier 3, and
  the departure path refuses it later, so it fails closed, as on main. The sibling tie refuses exactly this case
  for two straight edges (`TieRefused::HigherOrder`).

## Measured

R1 refused every Zero bend in a probe (run 51950594168, topo): five rows went red. Three are valid bodies (a slab
united with lumps whose line edges lie on its top; a plate joining an edge in its face; the pinch unions tilted 0.5 to
30 ε, whose edges lie within the band of the face, not on it). The fourth is an invalid body whose pinned refusal
list gains an `EdgeIntoCornerUnparted`. So refusing every Zero refuses valid bodies.

## The question (Ev's)

Which reading stands:

1. **As now:** a Zero bend keeps no fact and refuses nothing; the departure path refuses the third-order kind.
2. **A middle reading:** refuse a Zero bend unless the edge lies on the face's carrier to the band over its arm, as
   `on_plane` and check 5 already read for a plane.
3. **The letter of PR 9070:** every bend inside the band refuses, the Zero ones included.

## Close condition

Ev's ruling, and a unit that builds it if it is not option 1.
