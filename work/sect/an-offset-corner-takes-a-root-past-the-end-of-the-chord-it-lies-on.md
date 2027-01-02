---
id: an-offset-corner-takes-a-root-past-the-end-of-the-chord-it-lies-on
kind: issue
title: An offset that built refuses VertexDisagreement: the corner's root on a section's chord is the nearest over the whole section, past the chord's end
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
pr: 11177
---

`offset_derive::plane_spline_root` takes, of a moved plane's roots along a
spline edge, the one nearest the old corner's parameter, over the carrier's
whole domain. Until PR 10717 a chord on a spline wall stored its net cut to
the chord, so a root past the chord's other end was not on the carrier. It is
now, and where it is the nearer one the corner takes it.

## The body

The square loft of degree 3 through half-widths 0.852, 1.19943, 1.0757 and
1.0141 at z = -1, -1/3, 1/3 and 1: each wall climbs steeply to a peak near
z = -0.36 and falls gently after it. Take away, at the default ε:

1. everything above the plane `y + 0.3 (x - 0.3) = 1.1982`, a flat across the
   top of the +y wall's bulge;
2. everything past `x = 0.3`.

The side cut meets the wall in one curve, which the flat's plane crosses
twice, at z = -0.425 and z = -0.304. The wall is kept on both sides, a chord
each. Then `replace_face_offset` moves the flat inward:

| Move | PR 10717's first parent, `62ec8c7e05^1` | main, `7f737785e` |
|---|---|---|
| -0.15 | builds; volume 6.088421970509, the direct cut's 6.088421970509 | `VertexDisagreement`, gap 1.3259 |
| -0.10 | builds; volume 6.105684484285, the direct cut's 6.105684484284 | `VertexDisagreement`, gap 1.0208 |
| -0.03 | builds; volume 6.114942971938, the direct cut's 6.114942971938 | builds; the direct cut's volume |

The gap at -0.15 is the distance between the two crossings, z = -0.835 and
z = 0.491: the upper corner took the lower one's.

## A second body: an end face moved along one arm of a section

From the review of PR 11095 (`probe_an_end_face_moved_along_one_arm_of_a_section`
on `sect/review-11095`). A lofted slab with a bump in its +y wall, steep on one
side and shallow on the other, is cut by `y <= 1.125 + 0.15 x` to one side of
the bump, so its chord is one arm of a U. The end face `x = 0.4` is moved by `d`
with `replace_face_offset`, at the default ε, with the same answers from bases
at z = -0.5 and z = -0.45:

| `d` | PR 10717's first parent | `62ec8c7e0` (PR 10717) and `5b63551a2` |
|---|---|---|
| +0.02 | `ReanchorPastCarrierEnd` | moves |
| -0.02 to -0.3 | moves | moves |
| -0.4, -0.5, -0.6, -0.8 | moves, corners on the edge's own arm | `VertexDisagreement`, gap 0.81 to 1.38 |

By reading alone: a window left undecided anywhere on the net refuses the
corner too, though it lies off the edge. A loft's own strut after a split holds
its whole net as well, so that is older than PR 10717.

## Candidates that agree on a wrong root

The corner's candidates are held to each other within ε, and that is not
enough: each is the nearest root on its own carrier, and all can be the same
wrong one. Seen on main `7a17dacb6` with PR 11105's mend, at the default ε. No
wrong body came of it, because a later check refused each. Neither body below
has been run on PR 10717's first parent.

- **An edge comes out reversed.** The second body with half-widths 0.6, 1.05,
  1.2, 1.19, 1.17, 1.13 and 1.08 at z = -1, -0.8, -0.6, -0.3, 0, 0.5 and 1, so
  its long side is gentler. At d = -0.6 and past it both candidates take the far
  arm, below the base, and the certifier refuses as a kernel error
  (`DescriptionUncertified`, `StatedInterval`, `Forward(Negative)`).
- **No edge is reversed.** The +y wall through half-widths 1.15, 1.2, 1.02,
  1.08, 1.14 and 1.2 at z = -1, -0.55, -0.42, 0.2, 1 and 2, of degree 2 over
  x in [-1, 1]: a steep hump, a valley and a long gentle slope. Take away
  everything above `y = 1.028 - 0.2 (x - 0.4)` for z > -0.42, then everything
  past x = 0.4, and move that end face. At d = -0.4 it builds. At -0.6 the
  candidates disagree. At -0.7, -0.75 and -0.8 both take the hump, and
  `moved_edges_apart` refuses `MovedEdgesMeet`, a check that every build makes.

**Why no wrong body is expected, on paper.** Take a corner of three faces: a
plane and a wall that hold, and one plane that moves. The two that hold meet in
the section, and the chord leaves the old corner along it. A wrong root lies on
the other side of the old corner from the true one. Then either an edge at the
corner comes out reversed, which its certifier refuses, or the chord runs from
the wrong root back through the old corner and on through the true one, which
lies on the moved face's other edge, so two moved edges meet there.

It does not cover:

- a **closed section**, which has no other side of the old corner;
- **two faces moving** at the corner, where the section moves as well.

Neither was searched. It is an argument and not a proof.

## The rule (SECT, 2026-12-25)

The corner is the root that the old corner moves to as the face moves. The
old corner is at height 0 over the old plane and the moved plane at height d,
so the travel goes the way the height changes toward d, and the corner is the
first root met that way, wherever the chord ends. An outward move runs on past
the old end, as it does now. Where the height's rate at the old corner is in
the band the way is undecided, and it refuses typed.

A dip on the way that stays on d's side of the old plane changes nothing: all
of the section before the first root is on one side of the moved plane, which is
the side the direct cut keeps or takes. Moved in, a section that goes
back through the old plane first has no root for the corner, and refuses typed.
Moved out, the old plane is not asked about: the walk covers carrier that the
edge has not had, and the first root's reason speaks of the moved plane alone.
Where two planes move, the corner goes along the section that their common line
sweeps on the held wall, and the return is asked for only where each plane alone
would run the corner back along the other's old edge.

## What the rows found

`crates/sweep/tests/an_offset_corner_travels_along_its_held_edge.rs` holds
each moved body to the volume of the body cut at the moved plane.

- **The same mistake was made once more, a step later.** `read_ends` sought a
  derived section's foot of the corner from the section's end. With the end
  face and the top moving together both readings of the corner agreed, and the
  foot landed on the other arm, 0.45 m off (`VertexDisagreement`). The foot is
  sought from where the section passes the corner.
- **A closed section.** At rest an edge on one holds its own arc and no more,
  so the case the argument above leaves out does not arise along a held edge.
  A cut across a bore moves in along the arcs; past the bore it refuses
  `ReanchorCollapse`, and moved out it refuses `ReanchorPastCarrierEnd`
  (`reanchor-does-not-extend-a-spline-carrier-the-wall-would-carry`).
- **Two faces moving**, reached through `offset_surfaces_together`: the corner
  is read as one move and then the other, in both orders, and the two agree.
- **At ε 1e-6 the end face of the second body moved by -0.6 escalates**, its
  two corner readings 2.9e-6 apart (`VertexAgreement`). PR 10717's first
  parent `5a491af1a` refuses it with the same margin to the last digit, so the
  loss is not this unit's or PR 10717's.
