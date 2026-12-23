# The split and a curved face at a vertex on the plane

I read code only and ran nothing. Every pose outcome below is derived, not measured.

## Recommendation

**The split should ask two questions of a curved wall, not one. Each is asked only by the reader that acts on it.**

- **Question 1: is the face held to one side?** Does every point of the face lie, within the band, in the closed half-space on side `S` of the plane?
  - It is a claim over the whole face, read off the face's cover. No tilt, lever or curvature enters it.
  - It licenses "nothing of this face is cut; it goes to `S`".
- **Question 2: is there a knife edge?** At this vertex, does the wall meet the plane at a zero-angle wedge, with the material outside the wall?
  - It is a wedge at a point, not a claim over the face.
  - It licenses one act: refusing the cut.

A tangent plane at a vertex no longer stands for "the plane grazes the wall". These go:
- the bend readings (`Margin::sagitta` in rule (a), and `bends_into_material`);
- `TangentAtVertex`, `RulingGraze`, `Graze`, and the curved arm of `ClearFace`.

**Why.** What the split does with a grazed wall is put the whole face on one side. That is true or false of the face's points, and the tangent plane at one vertex neither proves nor refutes it. The knife edge is about the wedge the cut would leave, so it needs no extent beyond that wedge.

Confidence: `sure` that the present reading answers the wrong question and that question 1 is the right claim; `likely` on question 2's lever.

## Premise check

1. **"What does tangency claim, over which extent" is the wrong thing to settle.** One tangency reading serves two readers with different needs. No single extent is right for both.
2. **The bend reading decides nothing new.** Rule (a) reaches only cylinders and cones; `split_star` refuses the other curved kinds. Both are convex about their axis, so "bends into its material" is exactly "material inside", a stored bit (`FaceSense`). The apex arm already reads it that way (`ConeApex::material_inside`). So the sagitta's false Zero needs no better bound: the decision goes.
3. **Rule (b)'s "opposite `S`, a safety default" has no case, as far as I can find (`likely`).**
   - It fires only at a smooth edge or an in-face divider lying on the plane, with both neighbours on `S`.
   - If the face crossed the plane there, its neighbours would leave on opposite sides. So the pattern means tangency, or two readings that disagree.
   - The module docs call it "not a derivation". The one row I found that takes it, `an_unresolved_divider_goes_by_its_wall`, sets the classes by hand.
4. **The brief's test file is renamed** on that tree: `a_long_cylinder_grazed_about_its_seam_refuses_the_side_it_is_not_shown_clear_on.rs`. Since PR 9598 the eight poses refuse with `ClearOnItsNeighboursSide`, not the join's invariant.

## The design

Order at each vertex on the plane:

1. **In the plane, any kind of face.** If every point of the face is within the band of the plane (`AllZero`, today's door), the face goes with its material. The branch on "is it a plane" goes: the act needs that claim and nothing about the kind.
2. **Knife edge, only for a wall whose material is outside it.**
   - Read the sine between the wall's normal at the vertex and the plane's.
   - Lever it at the lesser of the face's reach and the wall's curvature arm (`folded_lever_arm`, the arm tier 3's edge-wedge check uses). The refusal is then about the wedge the result would have.
   - Zero refuses `KnifeEdge`; in band refuses; past the band, silent.
   - At a cone's apex, read it along each bounding ruling that lies on the plane, at that ruling's far end.
   - A wall with its material inside is never asked.
3. **Rule (b), at an entry on the plane with no corner to read and both neighbours on `S`.** Ask question 1 of each flanking face, plane or curved.
   - All held to `S`: the entry goes to `S`.
   - A known point across: refuse, the readings disagree.
   - Neither shown: refuse in band.
   - The default goes. A real corner edge still goes by its wedge, first.
   - A wall held to `S` that has a bound read across from `S` refuses as the same disagreement.
4. **Otherwise rule (a) says nothing of the face.** A crossing wall owes no "clear" claim, because nobody acts on one. That removes the `COPLANAR_STRADDLE` refusal of small oblique walls.

**Question 1 as a claim.** It is `AllZero` with the half-space in place of the plane: a point's stand-off is how far it lies outside, and zero inside. The proof is the far end of the cover's existing range (`Cover::stand_off_range`), decided not past the band on the far side. On a cylinder or cone face the cover is the convex hull of the boundary, plus the apex where needed, and its support is exact on arcs, so it is not loose for a graze (`likely`; I read `range_along`, not every trim arm). It should be a type of its own, so a face held to `S` cannot be passed as a face in the plane.

**What each reader may act on**

| Reader | Acts on |
|---|---|
| Face goes whole with its material | `AllZero` against the plane |
| Rule (b)'s side | the face held to `S` |
| Bend | nothing; the face's sense bit |
| Knife-edge refusal | the zero wedge at the vertex |
| Apex | the same two questions, no reading of its own |
| Join's pairing | the section's class (`wall_section`), never the vertex tangency |

**The join.** `fixed_partners` keeps the book's rule on a tangent section, as `line_pairs` does on an `AllZero` face. What a section's class holds its reach against is already an Open item in geom-core's README, and this should not settle it.

## The five poses

| Pose | Outcome |
|---|---|
| Plane tangent to a cylinder along a ruling | Material inside: whole body on the material's side, as today. A hole: `KnifeEdge`, as today |
| Plane tangent to a sphere at a vertex | Refused by kind before any sector is read (`split_star`), unchanged. If spheres are admitted: a ball lands whole, a spherical pocket is a knife edge |
| Plane through a cone's apex | Touching only the apex: bounds decide, whole. Along a ruling: convex whole, pit `KnifeEdge`. Crossing: two rulings, bounds decide |
| Long cylinder, tilt in band at the vertex but past it at the far end | The far vertex or a known point stands past the band, so the wall is not held to a side. The seam edge is not on the plane; bounds decide: whole, or a real sliver cut. Between ε and Kε at the far end: refused in band |
| Small curved patch | Every point within ε: in the plane, goes with its material (today `TangencyUnsupported`). Farthest point between ε and Kε: refused in band where a reader needs it. Larger: an ordinary wall |

**Worked example (the eight pinned poses).** Radius 1, length 100, plane turned `0.2ε` about the seam it holds.
- Today the sine is levered at about 100, reads 20ε, and refuses.
- The wall's farthest point across is `1 − cos(0.2ε)`, about 2e-20 at ε = 1e-9: Zero. The body lands whole, which is right.

**Other rows that should move from refusal to answer**
- The tilted round-ended bar (`a_plane_tangent_to_a_rounded_end_tilted_off_its_flat_…`): both faces lie on `S`; only the readings disagreed.
- The convex cone's `along` poses at ±0.2ε in the short-ruling table.

**New refusals to count**
- A hole tilted by less than ε over its radius at the vertex, with its far end past the band. I doubt anyone would write that naturally, so I expect nothing for Ev under PR 8299.
- Any body that reached the retired default.

## Ratified text

- **geom-core README, "A verdict over the extent".** Its list of what a stand-off is measured from ("the plane, surface or line") needs a half-space. This is Ev's to approve. No fourth claim is needed.
- **No ratified text on the split's curved reading turned up** in `DESIGN.md` or the topo and geom-brep READMEs. The rule lives in `rules.rs` module docs; `git log -S` leads to commit `2ff774608b`. I did not read its PR.

## Where it is written

In a new section of `crates/topo/README.md`, for example "What the split reads at a vertex on the plane", holding the two questions, their order and the reader table. `rules.rs` and `parallel_face.rs` should cite it and keep only mechanics. A separate split page would divide the topo contract for one rule. Adding the section is Ev's sign-off.

## Alternatives, each as a final state

- **A. Keep the tangent-plane reading; lever it at the curvature arm.**
  - For: smallest vocabulary; fixes the eight poses.
  - Against: it still acts on the whole face from one vertex. An axial tilt that is Zero at the radius and past the band at length 100 is called a graze.
- **B. Let the section table's "tangent" be the one reading for rule (a) and the join.**
  - For: rule (a) and the join cannot disagree. It is the strongest rival.
  - Against: the table reads a whole-wall pose at the face's reach, not the face. On the cone whose contact ruling is 1 long and whose opposite one is 100, a 0.2ε tilt reads as a crossing though no face point stands past 0.2ε. What its class claims is also unsettled.
- **C. A purely local, second-order reading with no extent.**
  - For: matches what a sector is.
  - Against: "whole body on `S`" is not local, and a zero with no extent means nothing against ε.
- **D. Keep the readings; rename the types and document the extent.**
  - For: no decision moves.
  - Against: valid bodies keep refusing, and a sagitta bounded from below stays behind a decision nothing needs.

All are reversible. The recommendation removes the most, and a bend reading could return if a saddle-shaped wall (a torus) is admitted.

## Suggested questions for Ev

1. May a stand-off be measured from a half-space, so "held to one side of the plane" is an `AllZero`?
2. Does the split ask the two questions above, in place of tangency at the vertex?
3. Does rule (b) refuse where no claim gives a side, in place of the "opposite `S`" default?

## Confidence on the load-bearing claims

- The bend equals the sense bit on cylinders and cones: `sure`.
- The curvature-folded lever for the knife edge: `likely`. It follows the edge-wedge check, whose curved case is geom-core's other Open item; if that moves, this follows.
- Reading the apex knife edge at the ruling's far end: `unsure`. For a ruling the star cut the corner at, "far end" is only the corner's arm. That is enough to refuse, since a cusp on any stretch is a cusp, and the convex case no longer uses it.
- An in-plane curved patch finishing downstream as a plane face does: `likely`, unbuilt.

## For the orchestrator

- **Not fixed here.** A plane turned about a ruling by more than the band at the rims' reach, but less than about √(2ε/r), is still within ε of tangent, yet the rim bounds read across. The cause is a curved bound's side taken as tilt times reach, filed as `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`. The disagreement refusal in step 3 would replace join failures such as `UnpairedLooseEnds` only where the wall itself has a bound read across.
- **Closed by this.** The cut-ruling half of `RulingGraze`, recorded in `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`.
- **Off the question.** `apply_rule_a` documents that the last sector wins where two whole-face acts give one entry different sides. It should refuse instead. Not filed.
- **Before specifying, count:** bodies reaching the default; hole and pit poses whose knife-edge verdict moves with the lever; both at ε = 1e-6, 1e-9 and 1e-12.

