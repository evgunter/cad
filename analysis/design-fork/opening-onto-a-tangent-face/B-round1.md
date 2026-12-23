# Designer B: what "shell, opened at F" means when F meets a neighbour tangentially

## Recommendation (likely)

**An opened shell is the body minus its offset, where each kept face moves inward by t and each opened face moves by nothing. What the offset does at an edge follows the edge's contact class, which the kernel already decides once per edge.**

`shell_open(B, t, Open) = B − offset(B; d)`, with `d = t` on kept faces and `d = 0` on opened ones. The offset's rule per edge of B:

1. **Crease, convex or concave.** The offset edge is the section of the two moved surfaces near the old edge. This is the closed shell's rule already. With distances (0, t) the section lies on F's surface, so the wall under the kept neighbour N ends on F's surface, in a rim strip of width t / sin a (a is the angle between the surfaces).
2. **Smooth (tangent).** Each side carries the edge along the common normal by its own distance. With equal distances that is one edge, which is today's tangent arm. With unequal distances it is two edges, and the strip of normal segments between them is a new face. I call it the *normal ribbon*: `e(s) − λ·n(e(s))`, λ from 0 to t.
3. **Both faces opened.** The edge is inside the opening and nothing is built there.
4. **Contact class undecided** (in the ambiguity band, or mixed along the edge). Refuse, naming the edge. This is `[intrinsic.no-guess]`.

The reason: at a smooth edge the two moved surfaces are parallel sheets a distance t apart. They have no section, so "find the edge where the moved surfaces meet" has no answer there. The only fill that keeps the wall exactly t thick up to its end, and reads nothing but the edge and its normal, is the normal segment.

Nothing was built or run; the geometry below is worked by hand.

## What a person sees

- **Twelve-edge block (60 × 40 × 30, r = 4, t = 2), top open.**
  - The flat top (52 × 32) disappears entirely.
  - The four top rounds and the corner balls stay whole, as a lip curling inward with wall exactly 2 mm.
  - The lip ends in four vertical planar strips 2 mm high (planes x = 4, x = 56, y = 4, y = 36; z from 28 to 30), which meet at right angles above each ball's pole.
  - The hole is a sharp 52 × 32 rectangle.
- **The tub without a lip.** Open the top, the four top rounds and the four top balls together. Edges between opened faces vanish (rule 3). The walls and vertical rounds end in ribbons, which form a flat 2 mm ring at z = 26.
- **Side face of the block with four vertical rounds.** The two creased edges (top, bottom) keep today's rim: strips of the face itself, 2 mm wide. The two tangent edges get ribbons in the planes y = 4 and y = 36, 2 mm deep. The four pieces close into one ring; they meet at (0, 4, 28) and its three mirrors.
- **Extruded wall running into a fillet's cylinder.** The same: a ribbon at the tangent line, perpendicular to the wall.
- **Tangent dome on a cylinder, dome opened.** A tube with a flat annular end at the junction.
- **Wall thickness near the opening.** Exactly t under every kept face up to a smooth edge. At a crease it is t measured normal to the kept wall, cut obliquely by F's surface.

## Premise check

1. **The question is one level down.** It is not "what does opening mean at a tangency". It is "what is the offset of a body whose faces move by different distances, at a smooth edge". Opening is that offset with distances (t, 0).
   - The refusals in the rows are the offset doors' missing case: `Tangent` ("only touches the neighbour there") in `offset_derive.rs`, and the azimuth gate in `offset_axial.rs`.
   - `offset_planes_together`'s module doc already speaks of per-chart distances dᵢ.
   - I did not check that the together doors accept d = 0 or solve a vertex that a ribbon reaches.
2. **"Closed shell first, then move the cavity's copy of F back" is a means, and a flawed one.**
   - It makes the opening depend on F's own inward offset, which the answer never contains. Opening a round whose radius is at most t must refuse `RadiusFloor` today, though the opened body is well defined.
   - It creates the gap in fact 2. The final state should derive the opened cavity once, with the opened faces at distance 0.
3. **"The rim is one ring of F" (fact 4) is true only when every edge of F is a convex crease.**
   - At a concave crease the rim lies on F's surface beyond F's edge. Example: open the riser of an L-shaped step; the tread's wall ends on the riser's plane, below the tread. `a_bulging_cap_…_refuses_typed` is this case, refused today as "not a band of the designated face".
   - At a smooth edge the rim is not on F at all.
   - With two opened faces sharing an edge, the ring surrounds their union (`shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue`).
   - So the rim is built per edge between an opened and a kept face. Those three rows and the two tangent rows are one gap.
4. **`opening-a-tangent-dome-ties-at-the-lift` proposes a tie-break towards the upper root. Under this rule that is the wrong body.**
   - It would keep a band of the dome 0.218 high as a lip tapering from t to nothing, at a 26° wedge where the cavity's cylinder crosses the sphere.
   - The dome's edge is smooth, so no root is wanted.

## Ratified text I would change

The O4 paragraph "Opened" in `crates/geom-brep/README.md`: "the cavity's side of each chosen face is moved back out to that face, and the pair becomes one ring".

- **Provenance.** O4 was ratified by Ev in PR 907 (2026-08-22). What Ev was asked there, and answered "sounds great", was that an opened shell is an ordinary closed thin solid and that `shell = B − offset_inward`. I read the PR body and its first four comments, each cut to 600 characters. In those, the rim's mechanism is agent wording that Ev did not discuss.
- **History.** The present sentence dates from the README rewrite `a94b23380` (2026-12-23). The checkout is shallow, so older history reads as a graft.
- **Change.** State the principle (distance 0 on opened faces, the per-edge rule by contact class) and mark the ring surgery as today's means for a face whose edges are all convex creases.
- **Who signs.** It changes what the clause decides at smooth and concave edges, so it waits for Ev.
- **Kept.** Both things Ev ratified, and it puts opened into the same form as closed.

## The cases

| Case | Answer under the rule |
|---|---|
| All edges of F tangent | F vanishes; the rim is all ribbons |
| Some tangent, some creased | Ribbons and strips of F alternate round the ring. F can survive as several disconnected strips, so lineage must name pieces of F |
| Chain past the first neighbour | Irrelevant. The rule reads only F's own edges; N is kept whole at t |
| Near tangent, decided a crease | Section on F: rim t / sin a wide, a thin wedge. Where it runs off what the cavity checks allow, it refuses |
| In the band | Refuses (rule 4) |
| Neighbour curving away (a cove) | Ribbon, as for a round |
| F curved | No special case. Today's creased curved mouths are unchanged |
| Several opened faces | Rule 3, then rims round each connected opened region |
| t at or past a kept round's radius | The closed shell's refusal (`RadiusFloor`, O1), unchanged. The way through is to open the round too, which premise 2 makes possible |

- **Near-tangent refusals should say the cause**: the width t / sin a and the edge. `[failure]`.
- **Continuity.** The answer jumps at a = 0. As a goes to 0 the crease answer's rim grows without bound for a planar N. For an N curving towards the material the section disappears at a finite a. So the present rule has no limit to be continuous with.
- **The cove under today's rule.** Extending N's offset does reach F there, sqrt(2rt + t²) in from the edge, and leaves a lip tapering to zero thickness. The rule above replaces that with a square end, so rounds and coves on one part end alike.
- **What the ribbon is.** Along a straight tangent edge it is a plane; at a circle it is a planar annulus, a cylinder or a cone, by the normal's direction. Along a general edge it is a ruled surface that is not a NURBS, and would be a fit (O2) or a *Not yet*.

## Why it is right as a final state

- **`[intrinsic.meaning]`.** The decision reads the edge's contact class, the fact that says whether a section exists. It does not read whether a root happens to be found.
- **One reader.** The README's Tangency section says how two faces meet is a fact of the whole edge, and every user asks one reader. The shell becomes one more user.
- **One rule for closed, opened and unequal walls.** A shell with different thicknesses per face would need no new decision.
- **Nothing made and then unmade**, and opening no longer inherits refusals about F's own offset.
- **The ribbon lies in the wall.** Each of its segments runs from the outside to the cavity's copy of the same point. (likely; I did not prove it clears a second wall where the closed shell is valid.)
- **Reversible.** The crease cases are unchanged from today. The smooth cases refuse today, so no body changes meaning.

## Alternatives, and why each lost

1. **Keep "section with F's surface" everywhere; refuse where there is none, with words that name the tangent neighbour.**
   - Coherent, but every opening on a fully rounded body has a tangent edge somewhere.
   - Opening more faces does not escape: open the rounds as well, and the rounds are tangent to the walls.
   - Where a section does exist at a tangency (dome, cove), it builds a lip that tapers to zero, which is not a wall of thickness t.
2. **Ribbon exactly where no section exists.** The switch would depend on t and on which way N curves, and it jumps too. Rounds and coves on one part would end differently. `[intrinsic.contingent]`.
3. **Ribbon at every edge (rim always normal to the kept wall).** A drafted tub would get a tilted rim instead of a flat one in F's plane. At an acute edge the ribbon leaves the body. It changes every non-right crease that builds today, for no gain.
4. **The distance definition: points of B within t of a kept face.**
   - Continuous in a, and the cleanest sentence.
   - It rounds every rim at an obtuse crease with a pipe of radius t about the edge.
   - At a tangency it keeps a strip of F t wide, on a quarter-round.
   - It contradicts the closed shell, whose cavity edges are sharp sections. It would have to change closed shells too, to be coherent.
5. **Opening F opens its tangent neighbours too.** On a rounded body the chain is the whole body. It belongs, if anywhere, as a selection convenience in the client, which the general form already serves.
6. **An angle below which a crease counts as smooth.** An invented constant; the band already exists. `[intrinsic.no-guess]`.

## Confidence

| Claim | Confidence |
|---|---|
| The rule (contact class decides; ribbon at smooth edges) | likely |
| The geometry of the worked cases | sure |
| The rim is per edge and the three rows are one gap | likely |
| Deriving the opened cavity in one pass is feasible in the present doors | unsure (not read deeply) |
| Other systems give the curled lip with a rim normal to the wall, and a flat end for an opened tangent dome | remembered, not checked; one web search found nothing either way |

## For the orchestrator

- **Naming changes.** `ShellNaming::rim_of` returns one rim per designated face. Under the rule a rim is a list of faces, each born of one (opened face, boundary edge) pair. F may survive as zero, one or several pieces.
- **Same door, another verb.** Moving one face while a tangent neighbour stays (`replace_faces_offset`) meets the same missing case. The ribbon is its answer there too, as a step. I did not weigh whether that verb's users want it.
- **Rows that would cite the rule.** The two dispatched rows; `opening-a-tangent-dome-ties-at-the-lift`, whose proposed tie-break should be struck; `shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue`; and the bulging-cap test, which would become a building case with its rim on the sphere below the junction.
- **Not done.** No file was written, no issue filed, nothing committed or built.