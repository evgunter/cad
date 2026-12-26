---
id: a-ring-through-a-cylinders-wall-unites-and-then-refuses-its-names
kind: issue
title: a full ring united with a cylinder it passes through builds and then refuses for a name: a seam whose two faces hold the same member faces
status: dispatched
opened: 2026-12-23
priority: P0
cost: M
design: true
branch: borders/ring-through-a-wall
---

Measured on main `312541cf0e` through the Python door, release build, ε 1e-9.

## Witness

A mug and its handle, the handle written as a whole ring: a cylinder of
radius 40 mm and height 90 mm, united with a torus of major radius 25 mm
and minor radius 5 mm, standing upright and centred on the wall at
(40, 0, 45). After 3.8 s:

> name emission failed: no naming rule covers this construction; the
> recipe and its result are sound: edge 9v3 is a union seam whose two
> faces hold the same member faces. There is no way through yet

The kernel's union succeeds, and the person gets no body. An elbow of
the same ring whose ends stop inside the wall unites and is named, which
is the way round it today.

## Where

`SeamSidesShape::InsideOneParent`, raised at
`crates/editor-core/src/names/emit_union.rs:2521` and worded at
`crates/editor-core/src/names/emit.rs:565`: "one parent the fold holds as
two faces meeting along an edge off every member edge, which no rule
names". Not traced: which face the two sides are (the ring's part outside
the wall or the wall itself), and whether the edge is one the union
should have left between two faces of one surface at all. Settle that
first. If the edge should not be there, the fix is the union's; if it
should, naming owes it a rule.

## Done when

The witness evaluates, its names survive a change of the ring's radius,
and the other shapes that reach `InsideOneParent` are listed.

## Traced (2026-12-24)

**The edge is the ring's own wrap edge, and it should not be there.** A
full `tube` is two bands, one face each, closed round the ring; each
band's seam meridian is a wrap edge, that one face on both its sides. The
wall cuts each band open. Where the seam stands outside the wall (it is
at the point farthest from the cylinder's axis in the witness) the open
band is left as two faces on either side of its old seam: edge 9v3 lies
between faces 6v3 and 7v3, both pieces of one member face. No author
wrote that cut and no reader needs it (`docs/DESIGN.md`,
`[topology.conventions]`). With the ring turned so that its seam falls
inside the wall, the same solid built and was named.

**Why the merge left it.** `merge_coplanar_faces` glues a curved run
whole or records it as skipped. A one-face wall cut open is a run of its
own and glues, which is why a pierced extrusion wall never showed this.
The ring's two bands lie on one torus, so all four pieces were one run;
gluing it closes the tube's own period, across the two cuts its section's
two pieces write, and the run was skipped with the leftover seam in it.

**Three repairs.** The two in the merge act on a cylinder or a torus, whose
chart has no singular point.

- The merge glues the parts of a skipped run that a wrap edge divides,
  each staged on its own (`Body::wrap_parts`). The authored cuts stay.
- A run was also skipped, as if it closed its period, where its faces only
  met round a vertex: the last edge the absorption leaves there dangles at
  that vertex. Such an edge goes with its free end now. Without this,
  gluing a part left the rest of the run a pair that tier 3 reads as
  unmerged, and a ring sunk across a block's side refused its own result.
- `joined_candidates` (`names/emit_topo.rs`) dropped a member edge with
  one face on both sides, so a wrap edge between two pieces of its face
  read as a seam and not as the member edge it lies within, which is what
  the ratified rule makes it (`names/README.md`, "Flush edges"). It
  matters where the merge still leaves such an edge (below).

Gluing more brought four readings into reach that had to follow it: a
joined set that one tied name covers whole is no tie (two stacked collars,
their seams turned apart, cut across the joint); a joined edge on a spline
is read off the join's record (a ring cut flat, a hole across the seam); a
part closed round a hole glues, its outline read off the face's own lift;
and a split leaves the wrap flag for its merge to read, and keeps the
birth of a crossing that a join kills in one half.

**One group is held back.** Where gluing would leave a torus cap as one
face inside one closed walk of edges that nothing else meets, the merge
skips it (`Body::held_cap`), because a second cut round such a cap finds no
edge to cross and refuses. A ring cut flat across its seam therefore keeps
the pieces it has on main. The hold-back goes with
`work/secttorus/a-cut-round-a-torus-cap-crosses-no-edge-and-refuses.md`.

**What it costs in names.** Two pieces of one face that one curved face
divides, and meets on both sides, can now share a name:
`two-pieces-one-curved-face-divides-tie-though-a-members-own-wall-tells-them-apart`.

Naming the leftover edge alone would have given a body whose two handle
faces were each a tie of two, so that a pick on the handle was
`Ambiguous`.

## What reaches `InsideOneParent`

| Shape | Now |
|---|---|
| a wrap edge left between two pieces of one band on a cylinder or a torus, its run skipped for the period: the witness; a ring or a hollow ring against one block or two, its seam outside them; a ring cut open with a hole or a bead across its seam; two stacked collars of one radius with a block through one of them, as three members of one union | glued by the merge |
| the same on a cone, whose runs the merge does not glue in part | stays, named as pieces of the member's edge, in some member orders only (`a-union-of-two-cone-collars-and-a-post-depends-on-member-order`) |

The first line was measured refusing on main and building on the branch.
Every pose tried there in all its member orders is named alike in them.
Three stacked cylinders and a post are not of that line, and do depend on
the order, as they do on main
(`work/topo/a-unions-stacked-coaxial-walls-finish-as-one-face-or-two-by-member-order.md`).

No other shape was found. The pieces of one parent meet along an edge of
the finished body only where a member had an edge, and a member edge
between two pieces of one member face is a wrap edge. This was argued and
hunted over the poses above, not proved. A wrap edge on a
carrier that places no point (a spline) is read from its fold row, as any
edge on one is.
