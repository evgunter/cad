---
id: a-joint-a-hair-off-tangent-refuses-the-body
kind: issue
title: A joint a hair off tangent refuses its body, because the edge is neither a crease nor a tangency
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-smooth-joint-whose-walls-part-in-band-refuses-sliver-join, a-seam-decided-pi-refuses-where-only-its-bend-is-undecided, 10099, 10486, 9727]
pr: 10745
---

The rule is in `crates/topo/README.md`, "How the wedge at an edge is read",
and DESIGN `[edges]` and `[topology.tiers]`: an edge is legal where its two
faces part, and nobody has to say whether it is a crease or a tangency
before the body is built.

## What the code does

- `sweep::swept::rest_by_wedge` reads the class of each strut to choose
  what the strut stores, and refuses `SliverJoin` where the class is in
  band. Its own doc calls it interim.
- `certify`'s shared-row arm (`crates/geom-brep/src/certify.rs`) refuses a
  row whose walls neither cross nor touch decidedly, and then drops the
  class that it read.
- Check 4 (`topo::validate`, `edge_wedge`) refuses an edge whose class is
  in band, whatever the edge stores.

So on main 22 of 45 sketches of a line into an arc, typed to 8 decimals,
and 54 of 177 typed to 9, refuse at extrude (ε = 1e-9; LEVER's scan,
`origin/lever/typed-tangent-scan`). A body that builds can refuse after an
intersection with a brick over the joint, as
`ResultInvalid(NotFinished(EdgeCertification))`: 1 of 74 at 5 decimals, 3
of 81 at 6, 12 of 57 at 7. With the class read more truly (PR 10099) none
of the 147 typed to 5 decimals builds, and none of the 169 typed to 6.

## The build

1. The shared row's certificate asks incidence alone. A line between two
   planes that is no row of either chart owes the same, for the strip that
   a cut makes narrow
   (`a_corners_strip_cut_down_refuses_at_rest`,
   `origin/lever/line-hinge-review-b`).
2. The sweeps state the shared row, and `rest_by_wedge` goes wherever a row
   is admitted.
3. Check 4 asks nothing more of an edge whose outward normals agree, and
   keeps for it a fact of its own: *open, turn not told*. The embedding
   question (`injective.rs`) must not read that as `EdgeClass::Seam`, whose
   second-order arm (`seam_parted`, `tangent_along`) concedes a zero rate
   that is not shown here. The plane through the edge square to the walls
   parts them at first order.
4. A door that cuts a face carries the edge's description, and does not ask
   the class again.
5. Then PR 10099's run and bend serve the edges whose normals oppose, with
   the bend signed, and the readers that ask for a class.

Two trials of 1 to 3 on main, apart from each other, built every valid
sketch at 4 to 9 decimals. In one, with the class withheld from the
embedding question, every body that built read `Embedded`, on two of the
scan's four rotations.

**Readers that take the stored form for the class**, to be cured with it:
`loop_joints::wedge_of` returns a corner for any `Intersection`;
`edge_join::pair_locus` takes two edges on one pair of planes as one line,
and must compare the selector or the carrier; `offset_axial::tangent_pairs`
finds tangencies by the variant. STEP import (`step-import/src/adopt.rs`)
refuses the same joints, and must recover what a native body stores.

**Not known**: a curved edge, such as a revolved rim, where no single plane
holds the edge and the pair rests on the graph separator; `Interval`,
`Sym` and other ε; STEP round trips; whether a face that narrows along an
edge can read as a crease at one end and none at the other, which is no
change in how the surfaces meet and must not refuse as mixed.

The ground is shared with SELECT (its unit 2 is step 2) and LEVER (PR
10486 shrinks to the doors that need a class for a decision of their own).
