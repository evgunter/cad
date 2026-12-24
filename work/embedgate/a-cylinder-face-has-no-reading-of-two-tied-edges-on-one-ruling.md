---
id: a-cylinder-face-has-no-reading-of-two-tied-edges-on-one-ruling
kind: issue
title: The question reads two tied edges on one ruling of a cylinder face as the chart's own seam, and refuses Uncertified Departure where the edge ends
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: H
---


## Finding

A valid body: a plate less the union of a rod and a square prism whose edge lies on the
rod's ruling, the rod starting inside the plate and the prism below it
(`sweep::all a_pierce_held_in_a_curved_face::a_cylinder_wall_holding_the_pierce_builds_in_every_op_and_order`).
The bore's wall goes a full turn, and both its ends are on that one ruling. The two edges
there are tied into one name. The question refuses the wall against each of the hole's two
walls that meet it there, `Uncertified { Departure }` at the tied edge, six times over the
test.

Measured on the gate at `758e427dbb` with PR 10042's change taken in by hand and a vertex on
a cylinder let through (PR 10239). At the gate itself the body refuses its ties first.

**What refuses** (`crates/topo/src/injective.rs`):
- `present_chart_in` skips every edge that the face uses twice (`analytic_seam`), as the
  chart's own seam, which bounds nothing. The two tied edges look like one. So the wall is
  read over the whole cell, with no zero on the shared edge.
- Along the edge that does no harm. The hole's wall leaves the cylinder's own carrier at
  first order, and that carrier parts the two.
- At the edge's end it does. The hole runs on below the blind bore, so its wall's rim goes
  straight on past the vertex, a side read as past the shared cell (`Zero::Past`). The
  carrier arm signs no such side (`past_read`, asked with no partner), and a plane through
  the edge cannot sign a part of the wall that lies on both sides of it. The pair splits to
  the smallest cell. All six refusals stop at that vertex.

A plane face has this reading since PR 10023 ("two tied edges of one face are its rim on
both sides"): `present_plane` reads the two sides apart, one for each use, and `sectors`
does so at a vertex.

## Fix

The same reading on a cylinder, with the same order, separators and refusals:
- where the edge that the face uses twice is one that the pair shares, the face's part is two,
  one for each use, each clipped at that use's own chart line. The lines are a turn apart,
  or one line where the wall is less than a turn;
- at the edge's end, each part is also clipped by the rim there;
- each part names its use, and `turns_beside` holds it to its own edge's turn.

Rows it needs:
- first, the certificate expected at the end vertex, on an untied blind bore;
- a wall whose own seam is on the shared ruling, and one whose seam is elsewhere;
- must refuse: a wall over less than a turn, with the partner crossing in on one side only;
- must refuse: a pair that does not share the tied edge, crossing the wall beside it. The
  readers that skip a seam (`unplaced_line`, `strip_empty`, `walls_beside`, `chart_walls`)
  leave the tied edge out, which only makes the face larger.

## Closed

`injective::present_two_sides` reads a chart face beside an edge that it uses twice and
the pair shares, as several parts: one for each use, and at the edge's end one for each
visit the loops make there. The body above builds at three bearings, with the bore's floor
rim a full circle and with it cut into two arcs
(`a_pierce_held_in_a_curved_face::a_bore_closing_on_a_square_holes_corner_builds`).

- **What parts the two at the edge's end** is the hole's wall's own plane, which signs the
  bore's two parts, one on either side. The side that runs on past the vertex is not read.
- **A full circle's two ends** are both at the vertex, and a corner there is read at its
  start alone, so on one side of the ruling. Each part names the end its visit passes.
- **A wall's own seam tied to a partner's edge** is read alike, and no body here needs it:
  the wall's carrier already reads the pair, at the seam's ends too
  (`record_ties::a_wall_on_both_sides_of_a_shared_ruling_is_read_on_each`).
- **A tied ruling that stops inside a wall** is a slit's tip, whose one visit passes both
  uses and has a part on each side. Two bodies bring one: the notched cone
  (`a_slit_tip_at_a_cone_apex_reads_its_full_turn`) and the grooved block less a trench,
  whose keel is a slit of the bore (`a_slit_tip_on_a_curved_face_reads_its_full_turn`).
- **A visit that goes three quarters round** the vertex is refused: cut to its own side of
  the ruling it would lose a quadrant. No body is known to have one.
- The readers that take an edge used twice for a seam and leave it out are unchanged.

`a_cylinder_wall_holding_the_pierce_builds_in_every_op_and_order` stays red on
`EdgeFaceOffPlanes`, the edge along a ruling
(`the-gate-has-no-tie-reading-for-an-edge-on-a-face-inside-a-solid`).
