---
id: a-cylinder-wall-drafts-into-a-cone
kind: issue
title: A cylinder wall cannot be drafted: it becomes a cone, and topo::draft_faces takes plane walls alone
status: review
opened: 2026-12-23
priority: P1
cost: H
branch: newverbs/draft-cylinder-cone
pr: 11600
---

`docs/DRAFT-DESIGN.md` DR1: a drafted cylinder is a cone about the same
axis, through the circle it meets the neutral plane in. `topo::draft_faces`
refused the wall by its kind, and a plane wall that runs smoothly into a
round with it.

A cylinder whose axis runs along the pull now drafts, alone or with the
walls and rounds that it runs into (`tapered`, `crates/topo/src/draft.rs`).
So a block whose upright edges were filleted drafts with its fillets
selected, each losing as much radius as its walls move in. A fillet that
is not selected refuses (`DraftError::NeighbourTangent`), which offers
selecting it, or drafting first and rounding after.

What still refuses has other rows: a cylinder that leans from the pull or
that the neutral plane cuts askew, and any other curved wall
(`a-cone-or-spline-wall-cannot-be-drafted`), which includes a round wall
drafted already; an edge on a parabola or a hyperbola
(`a-drafted-wall-cannot-cut-a-cone-in-an-open-curve`); and, at `Interval`
alone, a bar whose end is a dome
(`a-drafted-bars-corner-on-a-ball-is-undecided-at-interval`).

## The design

**The cone.** A cylinder of radius `r` drafts by `α` where its axis, the
pull and the neutral plane's normal are all parallel: only then does it
meet the neutral plane in a circle and lean from the pull by one angle
all round. At a signed height `z` along the pull from the neutral plane,
its radius is `r − z·tan α` where the material is inside it (a boss, a
rounded corner) and `r + z·tan α` where it is outside (a hole). So the
cone has the cylinder's axis, slope `tan |α|`, and its apex on that axis
at `r / tan α` from the neutral plane, along the pull for the first and
against it for the second. A plane tangent to the cylinder, drafted by
the same `α`, is tangent to that cone along a ruling.

**What refuses, before anything is applied:**

- an axis or a neutral normal that leans from the pull. A wall of
  constant lean through an ellipse is no circular cone;
- an apex that the wall reaches. The radius is read at both ends of the
  wall's height and has to be decided positive at each, since it is linear
  between them. A 1 mm fillet at 1° runs out 57 mm from the neutral plane;
- a tangent neighbour that is not drafted with it.

**Its edges.** Each is a closed form or refuses, but for the marched
sections in the last line:

| Edge of the cone | Its new curve |
|---|---|
| a drafted wall it was tangent to, plane or cylinder | the shared ruling |
| a plane square to the axis | a circle |
| a plane that leans less than the cone's rulings | an ellipse |
| a steeper plane: the flat of a D-shaped boss, drafted or not | a parabola or a hyperbola, refused |
| another drafted cylinder that it crosses | two cones of one slope: a conic, refused |
| a held cylinder, sphere or torus about its axis | circles |
| a held cone about its axis | a circle, marched, at f64 (`a-coaxial-cone-pairs-circle-is-marched`) |
| a held cylinder, cone, sphere or torus elsewhere | the marched section, at f64 |

**One angle a draft** (DR4), so a rounding between walls drafted by two
angles never arises in one draft. In a second draft the wall is tangent
to a cone that would have to turn too, and refuses.

A probe of the shared ruling at 0.25°, 1°, 3° and 10°, for a cone against
a plane and against another cone, on each side, certified at f64 and at
`Interval`, at 1e-6, 1e-9 and the least ε. The exceptions are two cones
at 0.25° over 1 m at `Interval` and the least ε, which read in the band.
Whole bodies with such edges draft at `Interval` at all three
(`crates/sweep/tests/draft_round_walls.rs`).

The tangent refusal offers the second way through as well: select
the rounding too.
