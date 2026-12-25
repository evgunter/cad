---
id: only-a-lofts-edges-end-where-their-faces-turn
kind: issue
title: Only a loft's edges end where their faces turn from convex to concave; any other door leaves the edge whole and tier 3 refuses it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

DESIGN `[topology.conventions]` says that an edge ends where the way its
two faces meet changes, whichever door made it. One operation cuts there
(`topo::construction::Construct::part_at_changes`,
`crates/topo/src/crease_run.rs`), and today the loft, the path sweep
over stations and the Boolean, for the seams it mints
(`describe_minted_edges`), are its callers. What is left:

- **A Boolean's fold, pinch or undecided change** leaves the seam whole, and
  its description or tier 3 refuses it in words that name no turn.
- **The other doors.** A blend, an offset and an import each
  give an edge its description, and none asks for its changes. An import
  is the likeliest to meet one: a file whose author's kernel held the
  edge whole is refused `MixedDihedral` here. No such file is in hand.
- **Two analytic faces.** The reader (`WedgeWalk::changes`) reads the
  cover of a spline chart's row, against another row, a plane, or for an arc
  rim a sphere, a cylinder, a cone or a torus. Between
  two analytic faces it answers `None`, and the edge stays whole.
- **A change to or from a tangency** that lasts along the edge. DESIGN
  names it beside the change of sign. Within one knot span a wall's sine
  is one polynomial, so it cannot vanish along part of the span; across
  an interior knot, at v-degree 2 or more, it can. No body that does is
  known. Such an edge stays whole and tier 3 refuses it.
- **A turn that the reader decides on one side alone.** The contact reader
  halves an edge ten times and reads some 500 pieces of it, so a sign that
  changes in the last 1/1024 of an edge, or past which the faces lean only
  a few tens of ε, is not decided beyond the turn. The loft builds, the edge stays whole and
  its class stays open, which claims nothing false but leaves a turn
  uncut that a finer reading would decide: at the default ε a strut to a
  wall's point, leaning 2e-5 the other way over its last 1/2000
  (`sweep`'s `a_turn_beside_a_walls_point_is_cut_or_left_open`).

A dip that touches flat and returns to its own side is no change, and is
`work/embedsmooth/a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease.md`.
