---
id: a-failure-reads-in-kernel-vocabulary
kind: issue
title: a failed feature explains itself in kernel vocabulary, in metres, with nothing in the viewport saying what the colours mean
status: closed
opened: 2026-12-10
priority: P1
cost: M
branch: ux/failure-at-site
closed: 2026-12-14
pr: 9168
---

## Finding

Ev: "It's often hard to see what is going wrong when things aren't
rendering because of being invalid."

Driven: an 80 × 50 × 10 mm plate, one vertical edge filleted, then the
fillet's radius set to 60 mm. The viewport tints the upstream extrude
brown and lights one side face yellow; the Properties pane says:

> "Fillet 1" (ea89840f5a21) failed: the fillet op refused at the side
> wall over piece 1 of loop 0 step 0 of "Extrude 1" (a0b97e2cfa80): the
> clearance screen cannot certify that a support face survives: two of
> its boundary features are 0.05 m apart, nearer than the blend sets
> back from them; the screen is conservative by direction. Recourse:
> reduce the blend size, enlarge the band's support faces, or move a
> face the band reaches clear; if that face came after the edge, blend
> before it, re-picking the edges there

(`crates/sweep/src/blend/mod.rs:2399`), followed by "has no picture:
it did not evaluate, so there is nothing of it to move". The toolbar
gains `failed: "Fillet 1" (…)`.

What a person cannot get from this:

- **Where**: "piece 1 of loop 0 step 0" is the kernel's address of the
  face; the yellow face in the viewport is that face, but nothing in
  the viewport says so, and nothing says the brown body is the last
  good upstream body standing in for the failed one.
- **Why, in their terms**: "clearance screen", "support face",
  "conservative by direction" are implementation words. The plain
  version is "a 60 mm fillet does not fit on a 50 mm-wide plate".
- **How far to go**: "reduce the blend size" without the size that
  would fit, where the kernel has the 0.05 m it compared against.
- **Units**: 0.05 m, where every number the author typed was in mm
  (`prefer-the-authors-unit-over-metres`).

The profile refusal in `adding-a-path-step-breaks-the-profile` is the
same shape.

## Units (Ev, in chat, 2026-12-10)

"When a unit is actually stated the failure message should use it."
The working notation's default stays metres
(`prefer-the-authors-unit-over-metres`, closed), but a refusal about a
value the author wrote in a unit (the 60 mm radius here) speaks in
that unit: "0.05 m apart" is "50 mm apart".

## Design

The failure belongs with the picture (Ev: the information is all off
in the right pane). A node's failure is one value with four parts,
each written once, and every surface that shows it draws that value,
never words of its own (GUI-DESIGN G6):

- **What.** The decision's story (`[tolerance.recourse]` (i)), written
  in the kernel once per decision, in two parts: the *headline*, one
  line in the decision's lever comparing things the person made, and
  the *account*, the mechanism ("clearance screen", "conservative by
  direction"), written beside it in the same place. No layer above the kernel writes refusal words, so
  there is no second copy to keep in step.
- **Where.** The site, as a mention in `editor-core`'s `Sentence` (a
  named face, edge, vertex or profile step), which the `Speaker` says
  as the editor shows it: a profile step as the row the profile pane
  numbers. A kernel step or loop index has no `Display`, so "step 5"
  against rows 0–4 cannot be written. The Rust and Python text doors
  have a speaker of their own.
- **How far.** Numbers stay told quantities into `editor-core`'s
  `Sentence` and are said in the failure's notation: per dimension,
  the written unit of the slot the lever edits, else the unit the
  failing node's own written values share, else the working notation
  (geom-core README, "A number told to a person"). A sentence comparing
  50 against 60 says both in one unit. Where the decision can state a
  bound that passes, it rides the lever.
- **What to change.** The lever is data, a closed set per decision
  (the blend's size, the geometry at the site, declaring a cusp).
  `editor-core` resolves it to the slot it edits; each door spells it,
  so `.cusp()` is the Python door's spelling and not kernel prose. The
  viewer's `recourse` map turns it into an offer. A sized lever is a
  lead: it opens the radius field with "under 50 mm" stated beside it,
  never a one-click value nobody would keep (49.99 mm). An act the
  failure fully determines (declaring a cusp) is one click.

On screen, the fillet case: a callout at the yellow face, **Fillet 1
failed**: the 60 mm setback does not fit across this face (50 mm
wide), with the node a link and the lead to its radius field ("under
50 mm") beside it; the brown body
captioned "showing Extrude 1 in place of Fillet 1"; Properties draws
the same value whole (headline, account, site list, offers, the carried
chain). A failure whose site lights nothing docks its callout at the
viewport's edge; a node the failure merely reached stays quiet.

The first unit does the blend clearance decision and the profile
junction cusp driven above, the callout and caption, told quantities
and entity mentions in `editor-core`'s `Sentence`, and the unit rule;
the remaining refusals that format `{} m` or carry their lever as
prose are filed as a census, one row per crate.

## More cases (exploratory drive 1, 2026-12-11)

- Extrude distance 0: "the extrusion has no definite length across the
  sketch plane (it is in-plane or sliver-thin). Recourse: move the
  geometry". The fix is a non-zero distance.
- Empty profile on a face: "the face's chart's turn cannot be levered
  over what it carries … Recourse: mate a part that has a body". The fix
  is to add a loop (PR 8981 takes this one).
- Width 80 → 40 with holes at ±30: "profile has 5 outer boundaries
  [0, 1, 2, 3, 4]; one face region per profile". It does not say the
  holes now lie outside the outline; the plate, extrude and fillet all
  vanish rather than showing last good (see
  a-half-typed-value-hides-the-part-and-moves-the-pane).

- 2026-12-13 — (UX orchestrator, filed by a lane) **The empty product's recourse names an act the GUI does not have.** `ProductError::EmptyProduct` says "the product slot reads nothing, so the document has no product. Recourse: set the product to a body in the world" (`crates/editor-core/src/product.rs:305-309`). The GUI's act for this is **Add to the product** (`crates/viewer/src/recourse.rs:249`, `ADD_TO_THE_PRODUCT`), and nothing in the GUI is called "set the product" or "a body in the world". The sentence reaches the screen through a part with no product: an InstantiatePart node's failure reads "the part has no product: the product slot reads nothing … Recourse: set the product to a body in the world" (`crates/editor-core/src/eval/parts.rs:481-486`; driven in `a-part-with-no-product-is-offered-then-fails`). There the act is in the other document, so a one-click offer cannot carry it, and the words have to name the act: "open the part and Add its body to the product". `StrandedProduct`, `ProductOutsideWorld` (`product.rs:315`, `:320`) and `DocEdit`'s `ProductRead` (`crates/editor-core/src/edit.rs:5665`) say the same kind of "set the product to …". `work/borders/a-product-faults-recourse-cannot-be-said-apart-from-its-story.md` covers the same three arms from the other side: the sentence printed beside its own controls. The lever-as-data part of this row's Design is where these arms would name the act.
