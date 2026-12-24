---
id: a-joint-a-hair-off-tangent-refuses-the-body
kind: issue
title: A joint a hair off tangent refuses its body, because the edge is neither a crease nor a tangency
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-smooth-joint-whose-walls-part-in-band-refuses-sliver-join, a-seam-decided-pi-refuses-where-only-its-bend-is-undecided, 10099, 10486, 9727]
pr: 10745
---

The rule is in `crates/topo/README.md`, "How the wedge at an edge is read",
and DESIGN `[edges]` and `[topology.tiers]`: an edge is legal where its two
faces part, and nobody has to say whether it is a crease or a tangency
before the body is built.

## What is built

Steps 1 to 4 of the build, for walls with closed forms:

1. A row of both walls' charts is certified by incidence alone, and so is a
   line between two planes, whatever way it is named and at any angle, zero
   included. Whether two faces are one is check 12's question.
2. The sweeps, the union's seams and STEP import state the shared row, with
   nothing asked where the two faces run on. Where they do not (a cusp, a
   blade), the sweeps ask the wedge as before, and refuse `SliverJoin` in
   the band.
3. Check 4 keeps `EdgeClass::Open` for an edge whose outward normals agree
   and whose class is undecided. The embedding question concedes nothing
   beside it.
4. A door that cuts a face or grafts a body carries the row, whose
   certificate reads no class, so an operation answers alike in either order
   of its operands.

The scan of a line into an arc, typed to 4 to 9 decimals, extrudes, revolves
whole and in part, reads embedded, and is cut, joined and re-validated
beside the joint
(`crates/sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs`).

## What is left

- Step 5, with PR 10099: its run and bend serve the edges whose normals
  oppose, with the bend signed, and the readers that ask for a class.
- A row between two spline walls
  (`a-row-between-two-spline-walls-is-still-asked-how-they-meet`).
- An edge whose class varies along it
  (`an-edge-whose-class-varies-along-it-refuses-though-its-faces-run-on`).
- A circle on a spindle torus, which has no row to state
  (`a-spindle-chart-has-no-pcurve-lane`).
- An edge stored as a tangency (`TangentIntersection`), such as the seam a
  split leaves along a tangent ruling, keeps a certificate that reads the
  class. A door that certifies it again on a boundary not yet finished
  (`two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face`)
  can still answer by that boundary.
