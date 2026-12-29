# Designer C: a loft that ends at a point

## Recommendation

**A loft is a stack of outlines with two ends, and each end is one of two things: flat (the last outline, filled in, as today) or a point (a place past that outline where every wall comes together).** The point belongs to the *end* and is not one more section in the list. So:

- the document's loft says `start: flat | point at a station` and `end: flat | point at a station`, beside its outlines;
- the point stands at a **station**, the same chain of slides and spins that places every later outline, from the first outline's origin. So height and offset are ordinary length variables;
- the match speaks of outlines only. Every strut that reaches an end outline runs on to its point, so nothing is written or chosen about it;
- the walls follow from the ratified wall rule with nothing added: an outline curve that is one constant point. At v-degree 1 the last slab is exactly the cone over the outline from the point;
- the body has one vertex there, no cap and no rim. The vertex is named by the end, as the cap is: `Tip(End)` where `Cap(End)` was.

"End" here is `start` or `end`; a "slab" is the stretch between two consecutive stations; a "strut" is a seam that the match lays through the outlines.

Confidence: **sure** that it belongs in the loft, that it is placed by a station, and that the match says nothing of it. **Likely** on "two ends" over "a last section that is a point"; that is the one real choice for Ev.

## Premise check

1. **"Every section is a profile" is the document's fact, not the kernel's.** The kernel already lets a section give a wall a point for its rim (`strut::Rim::Point`, `RimPiece::Corner`), builds the wall as `(1 − v)·apex + v·side(u)` and lays its topology. What it lacks is (a) an end where *all* walls do so, hence no cap, and (b) a way to say it, since a point today must be a vertex or a place on a side of a drawn loop. The missing concept is **the loft's end**: "the last section" and "the flat face over it" are one thing now, and nothing represents the second.
2. **The row's worry about strut order is no worry.** `Orders` refuses where every section holds all struts at one point. An end's point is no outline, so it is never asked; the outlines order the struts, as they do now.
3. **The row's answer on holes (they "meet the outer wall there, so refuse") is too strong.** The cone over an outline with a hole is a definite solid. Its outer wall and its hole's wall touch at one point, which DESIGN `[topology]` represents as two vertices on one shared point ("the body meets itself only where it says so"). It is unbuilt, not meaningless.
4. **The need is real beyond Ev's question.** `demos/tour/src/lily.rs` says of its lofted leaves and sepals: "What the loft cannot do is close the tip to a POINT … The tip lenses are therefore small but real, and left visibly so."
5. `docs/KERNEL-VERBS.md` ("Loft to a point": use a revolve, or planes) covers only a round section on its axis and a hand-built pyramid.

## What the finish makes of a tip (run, not read)

I made `loft_body` give every wall of its last section one point (some 25 uncommitted lines in `cut_sections` and `assemble`: the face that would be the cap becomes the last wall). At `f64`, the default ε, v-degree 1, over a square, a triangle, a concave L (the point over it, and far outside it), a circle on its axis and off it, a two-arc lens, a stadium, and a square and a circle each with a smaller outline between:

- **Main's finish passes every one**: one vertex at the point, no cap, volume within 1e-14 of `A·h/3` (or the two slabs' sum), a watertight mesh, 0.2 to 2.3 s in a debug build.
- **The embedding question (`topo::clearance::embedded`), which main's finish does not ask yet, refuses all twelve**, always at two neighbouring walls: the 65,536-pair budget, or `Uncertified`, `Departure` for the two circles on their axis. It looks like the defect of `work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md` (likely: there one wall of the two comes to the point, here both do), and a tip puts it on every strut. **So that row has to close before the gate asks the question, or every loft to a point is lost on that day.** A pyramid whose sides are stored as planes already passes the same search (the test `a_pyramid_holds`), so the flat-wall row should cure the polygons by itself; cones off their axis need the embedgate row.

## Why the end, and not a section that is a point

The alternative, L, turns `LoftSection.profile` into "profile or point". Both give the same bodies where both work. They differ in what can be written:

| | point as a section (L) | point as an end (recommended) |
|---|---|---|
| A point between two outlines | can be written, refused by a check | cannot be written |
| A point first | cannot be written: the first section is the loft's plane and axes, and a point has none. So a spike that hangs *below* the first outline cannot be written either, since a loft stacks forward only (`ReversedStacking`) | `start: point`, stationed from the first outline like anything else |
| Both ends points (a spindle, a leaf, a lens) | cannot be written | can |
| A strut's end on the point | the list has a slot for it that means nothing | no slot: a strut has one end per *outline* |
| One spelling per body | – | yes: forward stacking means a point above is `end` and one below is `start` |

What it leaves possible that should not be: one outline with two flat ends (fewer than two stations). The edit door refuses it, as it refuses one section today. `then` may otherwise be empty.

## Every question the statement asks

**Placing it.** The station's slides are `Length` variables, so a dimension or a shared parameter moves the point. A mate does not, and should not: a mate places a whole body, and the tip is part of the loft's construction, as a later outline is. Once built, the tip is a vertex, so other things can mate *to* it. A station spin still moves the point where it comes after a slide.
- *Later form, not now:* standing the point on a `Point` pose of the loft's own space (a vertex of the body its first outline is drawn on). `[variables.poses]` admits it. It is the question `work/trace/a-lofts-later-section-may-not-be-drawn-on-a-frame.md` asks for outlines ("a station that reads a frame"), and should be answered once for both. `station` being a value of its own leaves room.

**Outline to point and back.** Changing the end writes the loft again (`SetLoftSections`, which gains the two ends).
- Making the last outline a point removes that outline and its id, and sets the end. Going back adds an outline with a new id, except by undo, which restores the old. This is what removing and adding an outline does today.
- `in_order` and `wrap` survive untouched. A list of struts loses the removed outline's column, and struts that differed only there become one strut written twice (rectangle→circle by 8 struts becomes 4 pairs). The kernel refuses that (`StrutTwice`), so **the tool that makes the edit drops the doubles**; the kernel does not.

**The match.** Required as today. With one outline, `in_order` always decides it, `wrap` says the same for a convex outline (a point touches every plane that any side touches) and refuses a concave one as it does now. A list may still add struts part way along sides. The viewer hides the match row while there is only one outline, since there is nothing to match.

**Walls at v-degree 1.**

| Outline's side | Wall | Form |
|---|---|---|
| straight | flat triangle | plane |
| arc | piece of an elliptic cone, or a circular one where the point is on the axis | exact rational net; the `Cone` kind on the axis |
| spline or ellipse | general cone over the curve | exact net, once lofts take such sides (`work/splinewall/…`) |

*Planes and cones are not this design's to decide*: DESIGN `[surfaces]` and Ev (PR 10347) already require them of all lofts, in `work/sectarms/a-lofts-flat-wall-is-stored-as-a-spline.md` and `…cylinder-or-cone-wall…`. But every face of a pyramid is flat, so until the first lands a person cannot sketch on or mate to any side of the thing Ev asked for. **Build the flat-wall row with this one.**

**The last slab never crosses itself.** The cone over a simple region from a point off its plane is embedded, whatever the outline and wherever the point (each level is a scaled copy). So for one outline and a point, the standing gap that "nothing checks that a loft's walls keep clear of each other" does not arise at all. With more outlines it stays as it is.

**More outlines, and v-degree.** Points count as stations: `1 ≤ v_degree ≤ stations − 1`.
- At degree 1, a slab per pair; the last is the cone.
- At degree 2 or more the ratified rule already gives the wall: `Σ L_k(v)·P_k(u)` with `P_k` constant. The kernel interpolates *weighted* points, so this is exact exactly where all outlines carry one row of weights (polygons, or arcs of equal angle matched to each other): the point takes that row. Build that now. Elsewhere it refuses `CornerRimDegree`, unbuilt, on the row that already owns common weights. The lily's leaves, whose arcs change bulge, are in this second group.
- A smooth loft to a point is still sharp at the tip. A rounded nose is a condition on the tangent at an end, which a flat end could carry too. It is another feature and `LoftEnd` is where it would go. Do not build it here.
- An interpolated wall can overshoot through the axis just before the tip (two circles where the middle one is under a quarter of the first, at equal steps, degree 2). That is a crossing of the existing unchecked kind.

**Names.** The vertex is `Tip(Start|End)`. A wall of the end slab is its outline's (section id, piece) and `Tip(End)`; a seam likewise with its vertex or strut. No new minted id: an end has at most one point, as it has at most one cap. A selection of the vanished cap or its rims fails and says so (N5). The tip is not offered in place of a cap: it is another kind of cell. Everything on the outlines that stay keeps its name.

**Holes.** Each loop runs to the point, with a vertex of its own there, and all of them share one point key. Refuse as `Unbuilt` until the finish reads sides at such a tie (`work/embedgate/a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate.md`). A tapered blind hole is a second loft, subtracted. When it is built, `Tip(End)` also says the loop.

**A point between two outlines** cannot be written. At degree 1 it is two solids that touch, which the author writes as two lofts and an operator that says which touch is meant.

**A point in its outline's plane** has no volume: `DegenerateStacking`, decided on the point's distance from that plane (a true pointwise length), in-band undecided. Only the outline's own normal is read, since a point has none. **On the wrong side**: `ReversedStacking`, whose recourse here is "put the point at the loft's other end". An extrude refuses a negative depth the same way.

**The finished body.** One vertex of valence n; each wall has a collapsed side there, which `[surfaces]` already makes a chart singularity and `[topology.tiers]` already requires to be a vertex. Mesh, volume and STEP read such walls today (`rectangle_to_circle`). A blend at the vertex needs three edges, so a four-sided pyramid's side edges do not blend to the tip, as for any such corner. That is the blend's limit, not the loft's.

**Viewer.** The Loft tool shows the stack with a row at each end: *Flat* or *Point*. One picked outline plus *Point* can be committed. It writes three slides, x, y and z, so all are editable values from the start (`work/doors/a-lofts-stations-…` says a station's shape cannot be changed later). Defaults: z as for an outline; x, y the middle of the outline's extent, rounded, since a rectangle drawn from its corner would otherwise lean to that corner. **Python:** `Node.loft(first, then, matching, v_degree, start=…, end=…)` with `LoftEnd.flat()` and `LoftEnd.point(station)`; flat is the default argument.

## Alternatives, and why each lost

- **A point as a section (L).** Above. Coherent, smaller vocabulary ("a loft goes through things"), and matches how other CAD programs' dialogs list it. Lost because it can write a point in the middle and cannot write one first or at both ends. If Ev prefers it, everything else here stands.
- **A profile that is a point.** No change to the loft's shape. Lost: every reader of a `Profile` (extrude, revolve, sweep) would then admit a value it has no meaning for.
- **The point as a pose** (a datum or a vertex). Lost as the *only* form: a free loft is in a space of its own, where no pose exists to read, so the simplest pyramid would need a datum first. Kept as a later form.
- **A verb of its own** (cone over a profile, or an extrude that scales to 0). Lost: it is the two-station case of this, so it would be a second way (`[one-way]`), and it cannot do the lily's leaf or a house with a spire in one loft.
- **Collapse a tiny outline automatically.** Lost: DESIGN `[surfaces]`, "a side that is tiny but not one point is a regular chart with a short edge", and `[intrinsic.no-guess]`.
- **Leave it.** Authors write a flat they do not mean (`[intent]`).

Reversible: the document form is the only sticky part, and nothing is released.

## Ratified text

No ruling is retired. The provenance of the sweep page's match section was not traced to a PR (shallow clone), so treat it as ratified. Changes:

- `crates/sweep/README.md`, "A loft's correspondence…": struts pass through every **outline**, not every section. New section **"How a loft ends"**: *a loft ends flat on its last outline or at a point past it; the point is one constant curve to the wall rule, and says nothing to the match.* Today's means and the two *Not yet* (holes; degree ≥ 2 with unlike weights) go beside it.
- `crates/editor-core/src/names/README.md`, "Loft walls": the tip's name.
- `docs/KERNEL-VERBS.md`: drop the "Loft to a point" row.
