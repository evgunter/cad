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
whole and in part, reads embedded, and takes a cut and a join whose other
operand stands clear of the joint
(`crates/sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs`). Of the
joints whose class is undecided, every one cut across by a plane square to it
joins again to one edge, at ε = 1e-9, 1e-6 and 1.37e-12.

## What is left

- Step 5, with PR 10099: its run and bend serve the edges whose normals
  oppose, with the bend signed, and the readers that ask for a class.
- A row between two spline walls
  (`a-row-between-two-spline-walls-is-still-asked-how-they-meet`).
- An edge whose class varies along it
  (`an-edge-whose-class-varies-along-it-refuses-though-its-faces-run-on`).
- A circle on a spindle torus, which has no row to state
  (`a-spindle-chart-has-no-pcurve-lane`).
- An operation that meets the joint itself still asks how its walls stand, and
  refuses many: a decided shallow joint cut across and joined again (20 of 730,
  14 of 298 and 21 of 783 at the three ε, on `Coincidence(Sectors, Moot)`), a
  copy slid along it
  (`a-body-united-with-its-copy-slid-along-a-shallow-joint-refuses`), a shell
  (`a-prism-with-a-joint-a-hair-off-tangent-does-not-shell`), and the export's
  own reading of a decided shallow corner
  (`an-extruded-prism-folded-just-past-the-band-does-not-re-import`).
- An edge stored as a tangency (`TangentIntersection`) keeps a certificate that
  reads the class. The split's section and the Boolean's smooth seam state
  a shared row where there is one, so what is left is a tangency that is no
  row of both charts, as where a ball whose axis leans meets a rod of its
  own radius. A door that certifies it again on a boundary not yet finished
  (`two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face`)
  can still answer by that boundary.
