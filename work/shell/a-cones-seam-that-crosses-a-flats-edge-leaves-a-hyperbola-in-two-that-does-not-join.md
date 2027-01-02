---
id: a-cones-seam-that-crosses-a-flats-edge-leaves-a-hyperbola-in-two-that-does-not-join
kind: issue
title: A tapered or chamfered shaft does not shell where its seam crosses a keyway's side on the cone
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the review of PR 12242. Lengths are in mm. A keyway of half width 3 and
floor 6.5, walls of 1, and a shaft turned in one piece, so with one seam. Each
refuses, and turned by a few degrees it shells:

- a cone from radius 12 to 9 over 60, a keyway between two ends: the seam at 16° or
  17° from its middle; with the keyway, which starts 12 below the middle, out of
  the narrow end, 16° to 19°; out of the wide end, 15° to 17°;
- radius 10 with chamfers of 2, the keyway out of an end: 18° to 22°.

A move through `offset_charts_together`, in or out, refuses alike.

**Why.** The seam cuts the edge between the cone and the keyway's side, and on the
moved wall it is clear of it, or the other way round. So the line of cuts comes off
(`cuts::move_past_cuts`), and the corner it left on that edge has to be joined away.
The side is a plane beside the cone's axis and cuts it in a hyperbola, which has no
closed form in `Curve3`: each arc is minted between its own two corners as an exact
rational quadratic (`geom_brep::OpenConic::Hyperbola`), a spline of its own. Two of
them do not run on into each other, `Body::join_edges_within` leaves the corner
(`JoinCarrierUnsupported`), and the move places it by the arcs alone. On a cylinder
the same edge is a straight line, and joins.

**The part has such a corner before any shell.** Where the keyway runs out of the
end it parts the chamfer, the boolean joins the chamfer's two sides over the seam,
and the corner that the seam made stays: with the seam at 20° the hyperbola is two
edges with a corner between them at radius 8.77, and no seam there. So a part has
two edges where one was drawn, whether it is shelled or not.

A taper's refusal is `CutNotLaid`, `CutTrouble::ArcsUnjoined`, whose advice, to turn
the wall, does help. The chamfer's is `MovedEdgesMeet` about the two arcs, which
says nothing of the seam that parted them: turning the shaft helps there too. Both
are held by `sweep`'s
`shell_keyed_shaft::a_cones_seam_that_crosses_the_keyways_side_refuses`, which turns
when this is built. At ε 1e-6 the taper less its keyway is not drawn
(`PierceCurvature` escalates).

**The way through**, not tried: two arcs of one open conic, the section of the same
two surfaces, are joined by minting the arc between their far ends anew, as the
section reader does. The parabola has the same want. It is the closed-form half of
`work/honejoin/two-arcs-that-a-file-states-on-splines-of-their-own-do-not-join.md`,
where nothing says that the two arcs are of one curve but the surfaces beside them.

## Done when

The poses above shell to their drawn volumes, with a row, and the *Not yet* in
`crates/geom-brep/README.md` ("Cuts of a round wall") and in the module docs of
`crates/topo/src/offset_axial.rs` is gone.
