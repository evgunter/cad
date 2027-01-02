# Draft (DRAFT-DESIGN DR1–DR6)

Ratified (Ev, PR 908). The kernel verb is `topo::draft_faces`
(`crates/topo/src/draft.rs`), which drafts plane walls, whose neighbours
may be planes or curved faces that they cross (DR1, DR2, DR4, DR5). The angle that it takes is the wall's own
angle with the pull direction afterwards, whatever the wall leaned by
before. In a document it is `Node::Draft`, in Python `Node.draft`, and in
the viewer the draft tool (`crates/viewer/src/drafttool.rs`). The two
claims (DR6) are `topo::releases_along` and `topo::least_draft`, and in a
document `Claim::Releases` and `Claim::LeastDraft`. A document evaluated
with derivatives answers the least draft, and leaves the release
undecided, since a release is asked only where its answer can be
certified. What the page asks for beyond all of them:

| *Not yet* | row |
|---|---|
| a drafted cylinder, and so a wall that runs smoothly into a fillet, which has to be drafted with it (DR1) | [a cylinder wall drafts into a cone](../work/newverbs/a-cylinder-wall-drafts-into-a-cone.md) |
| any other curved wall (DR1) | [a cone or spline wall](../work/demould/a-cone-or-spline-wall-cannot-be-drafted.md) |
| a plane wall that would cut a cone in a parabola or a hyperbola, or uncover the pole of a ball (DR1) | [an open cut of a cone](../work/newverbs/a-drafted-wall-cannot-cut-a-cone-in-an-open-curve.md) |
| a plane wall that moves out across a cone which another face cuts in a hyperbola, as a conical groove in the top (DR1) | [a cone that another face cuts open](../work/newverbs/a-wall-beside-a-cone-that-another-face-cuts-open-cannot-be-drafted.md) |
| a wall whose rim, or a corner of it, would move across a ball's or a cylinder's seam (DR2) | [a rim across a seam](../work/newverbs/a-drafted-rim-cannot-cross-a-seam.md) |
| a wall that crosses a torus or a spline face, at `Interval`, and about one pose in four of a torus at `f64`, which is left undecided (DR1) | [a torus or a spline at Interval](../work/newverbs/a-draft-beside-a-torus-or-a-spline-refuses-at-interval.md) |
| a wall that crosses an elliptic cylinder, which only an import has (DR1) | [an elliptic cylinder and the clearance reading](../work/lathe/an-elliptic-cylinder-face-is-not-read-by-the-embedding-or-clearance.md) |
| a recorded touch between two cells of one solid, or a corner on a point two vertices of it share, on a face the draft changes (DR2) | [a draft that moves a recorded touch](../work/demould/a-draft-that-moves-a-recorded-touch-refuses.md) |
| an imported body in a document (DR2): `topo::draft_faces` drafts one, and no document operation of any kind holds one | [a document cannot hold an imported body](../work/export/a-document-cannot-hold-an-imported-body.md) |
| a corner of four faces or more that the draft would split, where the topology does change (DR2) | [a draft that splits a corner](../work/demould/a-draft-that-would-split-a-corner-of-four-faces-refuses.md) |
| a wall that passes its neighbour's plane under a neutral plane that their edge is not level with, though the body would be sound (DR2) | [a draft that turns a convex edge concave](../work/demould/a-draft-that-turns-a-convex-edge-concave-refuses.md) |
| whether a body releases (DR6) where two faces that lean one way are parted by no strip, ring, rim or boxes along their sides: a step on both sides along an ellipse or a spline, or one that is not convex and off by more than about half of ε at a corner; a round face that turns over, or a round hole's wall pulled askew, beside another. Also walls within ε that add up past it, and any body with a face on a torus whose axis is about 17° off the pull or more, or less where its hole is narrow beside its tube: 6° at a twelfth of the tube's radius | [a body releases by the outline of its shadows](../work/demould/a-body-releases-by-the-outline-of-its-shadows.md) |
| a body with a spline or a spindle face (DR6), of which neither claim is decided: such a face's lean is not read | [the lean of a spline or spindle face](../work/demould/a-spline-or-spindle-faces-lean-is-not-bounded.md) |
| a round face that leans by barely less than was asked over a small part of it (DR6), whose least draft is left undecided | [a face short by a hair](../work/demould/a-round-face-short-of-its-draft-by-a-hair-is-not-decided.md) |
| a body that is moved, or turned with its pull (DR6), which can be refuted in one place and not decided in another: where a line is sought turns on rounding | [a refutation is lost by a move](../work/demould/a-moved-body-can-lose-its-refutation.md) |
| a body whose release is refuted along a pull and not decided against it (DR6): the two ways try different lines | [refuted one way, undecided the other](../work/demould/a-pull-is-refuted-one-way-and-undecided-the-other.md) |

**Draft** tilts a solid's walls a small angle away from a **pull
direction**, so that the part releases from a mould. Each wall pivots
about its trace in a **neutral plane**, which stays fixed. A drafted
plane is a plane, a drafted cylinder is a cone, and any other drafted
wall is a ruled surface.

**DR1 — It starts with plane walls, and refuses the rest by kind.**
Everything a plane wall needs exists. A drafted cylinder mints a cone,
and a cone meeting a tilted plane is where consumers run out: the
section is exact in every case, a parabolic or hyperbolic arc included
(`crates/geom-brep/README.md` C1), but no fillet serves that crease.
That is work to build, not a decision to reopen.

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

A body of several solids is drafted solid by solid, since
`draft(p ⊔ q)` is `draft(p) ⊔ q` ([operations.operators]). So the
questions here are asked between the cells of one solid, and a wall that
leans into another solid refuses nothing: the draft builds, and the
overlap that it adds is an interference finding
(`crates/topo/src/draft/added.rs`). *Not yet*: the pivot line is asked of
the walls that share a surface, in whichever solids they are
([a wall's draft asks another solid's wall](../work/bypiece/whether-a-wall-drafts-depends-on-another-solids-wall-on-its-surface.md)).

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
