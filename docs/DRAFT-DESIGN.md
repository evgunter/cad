# Draft (DRAFT-DESIGN DR1–DR6)

Ratified (Ev, PR 908). The kernel verb is `topo::draft_faces`
(`crates/topo/src/draft.rs`), which drafts plane walls, and cylinders
whose axis runs along the pull, whose neighbours may be planes or
curved faces that they cross (DR1, DR2, DR4, DR5). A wall that runs
smoothly into a round is drafted with it. The angle that it takes is
the wall's own angle with the pull direction afterwards, whatever the
wall leaned by before. In a document it is `Node::Draft`, in Python
`Node.draft`, and in the viewer the draft tool
(`crates/viewer/src/drafttool.rs`). What the page asks for beyond
them:

| *Not yet* | row |
|---|---|
| any other curved wall, and a cylinder that leans from the pull or that the neutral plane cuts askew (DR1) | [a cone or spline wall](../work/newverbs/a-cone-or-spline-wall-cannot-be-drafted.md) |
| a drafted wall and the face beside it that would meet in a parabola or a hyperbola, such as a drafted cylinder and a flat on its side, and a plane wall that would uncover the pole of a ball (DR1) | [an open cut of a cone](../work/newverbs/a-drafted-wall-cannot-cut-a-cone-in-an-open-curve.md) |
| a wall that the neutral plane misses, flat or round, such as a boss's that stands above the parting plane: it refuses, though its hinge is as well defined (DR2, DR4) | [a wall that the neutral plane misses](../work/newverbs/a-wall-that-the-neutral-plane-misses-cannot-be-drafted.md) |
| a wall that crosses a cone which another face cuts in a hyperbola, as a conical groove in the top (DR1) | [a cone that another face cuts open](../work/newverbs/a-wall-beside-a-cone-that-another-face-cuts-open-cannot-be-drafted.md) |
| a wall whose rim, or a corner of it, would move across a ball's or a cylinder's seam (DR2) | [a rim across a seam](../work/newverbs/a-drafted-rim-cannot-cross-a-seam.md) |
| a wall that crosses a torus or a spline face, at `Interval`, and about one pose in four of a torus at `f64`, which is left undecided (DR1) | [a torus or a spline at Interval](../work/newverbs/a-draft-beside-a-torus-or-a-spline-refuses-at-interval.md) |
| a round wall that meets a cone that holds, or a hole across it, at `Interval` (DR1) | [two cones about one axis](../work/sectcone/a-coaxial-cone-pairs-circle-is-marched.md), and [a torus or a spline at Interval](../work/newverbs/a-draft-beside-a-torus-or-a-spline-refuses-at-interval.md) for the hole |
| a thin hole across a drafted bar at an ε of 1e-6, which is left undecided, and a chamfered or cross-bored bar in less than some tens of seconds (DR1) | [the time on a cone's pairs](../work/newverbs/a-draft-of-a-bar-spends-its-time-on-the-cones-pairs.md) |
| a recorded touch, or a corner on a point two vertices share, on a face the draft changes (DR2) | [a draft that moves a recorded touch](../work/newverbs/a-draft-that-moves-a-recorded-touch-refuses.md) |
| an imported body in a document (DR2): `topo::draft_faces` drafts one, and no document operation of any kind holds one | [a document cannot hold an imported body](../work/export/a-document-cannot-hold-an-imported-body.md) |
| a corner of four faces or more that the draft would split, where the topology does change (DR2) | [a draft that splits a corner](../work/newverbs/a-draft-that-would-split-a-corner-of-four-faces-refuses.md) |
| a wall that passes its neighbour's plane under a neutral plane that their edge is not level with, though the body would be sound (DR2) | [a draft that turns a convex edge concave](../work/newverbs/a-draft-that-turns-a-convex-edge-concave-refuses.md) |
| the two claims (DR6), as assertions of a document: `topo::releases_along` and `topo::least_draft` answer them of a body | [a body is certified to release](../work/newverbs/a-body-is-certified-to-release-along-a-pull-direction.md) |
| whether a body releases (DR6) where two faces that lean one way are parted by no strip, ring or rim: a part with both its ends rounded, along its axis; a step on both sides whose outline is not convex, or is along an ellipse or a spline; a round face that turns over, or a round hole's wall pulled askew, beside another. Also walls within ε that add up past it | [a body releases by the outline of its shadows](../work/newverbs/a-body-releases-by-the-outline-of-its-shadows.md) |
| a body with a spline or a spindle face (DR6), of which neither claim is decided: such a face's lean is not read | [the lean of a spline or spindle face](../work/newverbs/a-spline-or-spindle-faces-lean-is-not-bounded.md) |
| a round face that leans by barely less than was asked over a small part of it (DR6), whose least draft is left undecided | [a face short by a hair](../work/newverbs/a-round-face-short-of-its-draft-by-a-hair-is-not-decided.md) |
| a body that is moved, or turned with its pull (DR6), which can be refuted in one place and not decided in another: where a line is sought turns on rounding | [a refutation is lost by a move](../work/newverbs/a-moved-body-can-lose-its-refutation.md) |

**Draft** tilts a solid's walls a small angle away from a **pull
direction**, so that the part releases from a mould. Each wall pivots
about its trace in a **neutral plane**, which stays fixed. A drafted
plane is a plane, a drafted cylinder is a cone, and any other drafted
wall is a ruled surface.

**DR1 — It starts with plane walls, and refuses the rest by kind.**
A cylinder whose axis runs along the pull is served beside them, as a
cone, and any other wall is refused by its kind. A cone meeting a tilted
plane is where consumers run out: the section is exact in every case (`crates/geom-brep/README.md` C1), but no
consumer certifies a parabolic or hyperbolic arc on a cone yet, and no
fillet serves that crease. That is work to build, not a decision to
reopen.

**DR2 — It is one certified pass that replaces geometry.** On an
all-plane body draft changes no topology: walls get new planes, edges
new carriers, vertices new points, and every key survives. So it is a
kernel verb shaped like `topo::replace_face_offset`, over a set of
walls: decide everything first, read-only; apply to a clone; validate
once at the end. The step that places a vertex belongs to the pass and
is not a public mutator, so no uncertified intermediate escapes. (A
recipe can already spell a drafted extrude as a loft, but that cannot
draft an imported body or a boolean's result, which is what the verb is
for.)

What can go wrong is a margined predicate over the inputs, as for a
fillet (DESIGN `[verdicts]`): that the pivot line crosses the wall, that
a tilted wall does not sweep past its neighbour, and that no two walls
interfere at the requested angle.

**DR3 — It selects walls by which way they lean.** "Every face whose
normal leans against the pull direction" is a decided predicate, so it
is an arm of `GeomPred` with its own margin (the levered sine against
the pull direction) and an in-band refusal: `GeomPred::FaceLean`, whose
rules are SELECT-DESIGN §1's.

**DR4 — The neutral plane is a point and a normal**, as a split's plane
is, beside the pull direction and the angle. What the recipe wraps it in
is the recipe's.

**DR5 — A drafted face is a survivor.** It keeps its `FaceKey` and its
name, and has no birth row. Only a variant that splits a wall at the
neutral plane would mint names, on `SplitNaming`'s template.

**DR6 — That a part leaves its mould is two claims, and its author makes
them** (DESIGN `[assertions]`). They are two facts, since each can hold
without the other: an upright box leaves its mould and has no draft, and a
box with every wall tilted and a slot in its side has draft and is held
fast.

- **A body releases along a pull** where some two-part mould of it opens
  that way, which is that every line along the pull meets the material in
  one stretch. It is a fact of the whole body. A face that leans against
  the pull is not in itself a fault (a mushroom pulled along its stem
  releases), and an overhang between two towers is one that no single face
  shows. Upright walls release. It has no bound: it holds where no part of
  the body overhangs another by more than ε, measured square to the pull
  (DESIGN `[verdicts.bound]`).
- **Faces have a least draft** where they lean from the pull by at least
  the asked angle **at every point**. The faces are a selection or a whole
  body, and a face square to the pull leans the most there is. An angle
  matters by what it moves (DESIGN `[tolerance.epsilon]`), so a face is
  short by how far sideways it falls behind one that leans the asked angle.
  Where a round face turns over, as a ball does at its equator, it is
  upright and so short, and the answer says how tall the short part is.
  Whether that much is too much is for the author to say, who then claims
  the draft of the other faces.

The pull is read as the draft's own is, so one variable serves the draft and
both claims, and the draft's angle can serve as the asked one. Reversing the
pull changes neither answer. A claim that fails shows where: the line, and
the faces by which it leaves and re-enters the material; or the face, and
its point of least lean. It stops no build. The kernel answers of a body,
and so of imported ones, whatever the kinds of their faces.
