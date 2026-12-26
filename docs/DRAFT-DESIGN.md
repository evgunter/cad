# Draft (DRAFT-DESIGN DR1–DR6)

Ratified (Ev, PR 908). The kernel verb is `topo::draft_faces`
(`crates/topo/src/draft.rs`), which drafts plane walls among plane
neighbours (DR1, DR2, DR4, DR5). The angle that it takes is the wall's own
angle with the pull direction afterwards, whatever the wall leaned by
before. In a document it is `Node::Draft`, in Python `Node.draft`, and in
the viewer the draft tool (`crates/viewer/src/drafttool.rs`). What the page
asks for beyond them:

| *Not yet* | row |
|---|---|
| a drafted cylinder (DR1) | [a cylinder wall drafts into a cone](../work/newverbs/a-cylinder-wall-drafts-into-a-cone.md) |
| any other curved wall (DR1) | [a cone or spline wall](../work/newverbs/a-cone-or-spline-wall-cannot-be-drafted.md) |
| a plane wall that meets a curved face (DR1) | [a wall beside a curved face](../work/newverbs/a-wall-beside-a-curved-face-cannot-be-drafted.md) |
| a recorded touch, or a corner on a point two vertices share, on a face the draft changes (DR2) | [a draft that moves a recorded touch](../work/newverbs/a-draft-that-moves-a-recorded-touch-refuses.md) |
| an imported body in a document (DR2): `topo::draft_faces` drafts one, and no document operation of any kind holds one | [a document cannot hold an imported body](../work/export/a-document-cannot-hold-an-imported-body.md) |
| a corner of four faces or more that the draft would split, where the topology does change (DR2) | [a draft that splits a corner](../work/newverbs/a-draft-that-would-split-a-corner-of-four-faces-refuses.md) |
| a wall that passes its neighbour's plane under a neutral plane that their edge is not level with, though the body would be sound (DR2) | [a draft that turns a convex edge concave](../work/newverbs/a-draft-that-turns-a-convex-edge-concave-refuses.md) |
| the selector (DR3) | [a selector picks walls by their lean](../work/newverbs/a-selector-picks-walls-by-which-way-they-lean.md) |
| the checker (DR6) in a document, and at an angle: `topo::releases_along` asks a body whether it releases | [a body is certified to release](../work/newverbs/a-body-is-certified-to-release-along-a-pull-direction.md) |
| the checker (DR6) on a body where several surfaces lean each way, unless a fold or a hollow shows that it does not release | [a body releases by the outline of its shadows](../work/newverbs/a-body-releases-by-the-outline-of-its-shadows.md) |

**Draft** tilts a solid's walls a small angle away from a **pull
direction**, so that the part releases from a mould. Each wall pivots
about its trace in a **neutral plane**, which stays fixed. A drafted
plane is a plane, a drafted cylinder is a cone, and any other drafted
wall is a ruled surface.

**DR1 — It starts with plane walls, and refuses the rest by kind.**
Everything a plane wall needs exists. A drafted cylinder mints a cone,
and a cone meeting a tilted plane is where consumers run out: the
section is exact in every case (`crates/geom-brep/README.md` C1), but no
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

**DR6 — A moldability checker rides with it.** The checker certifies
that a body is one-to-one along the pull direction, from bounds on its
surfaces' normals. It shares draft's vocabulary and is the verb's
natural acceptance test, since a drafted body should certify mouldable
at its own angle. It is not limited to planes: normal enclosures exist
per surface kind, so it can judge bodies the verb cannot touch, imported
ones included.
