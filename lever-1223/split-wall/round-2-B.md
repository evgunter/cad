# Split-wall fork, round 2 (B)

I read code only and ran nothing. "Derived" marks an outcome I reasoned out.

## 1. Recommendation now, whole

**The split holds a claim about a curved face's own points, and only where a reader acts on it. The knife edge is a separate reading: the wedge the cut would leave.** The tangent plane at a vertex stops being a verdict. Both bend readings, `TangentAtVertex`, `RulingGraze`, `Graze` and the clear claim go.

**A named fourth claim, one-sided.** No point of the extent stands past the band across from side `S` of what it is held against. I take A's working name `AllOnSide`; the name is Ev's.
- It holds its extent, its side and its proof.
- `AllZero`, or `AllNonzero` on `S`, implies it. `SomeNonzero` across refutes it.
- It is stated for any carrier whose stand-off has a sign and for any extent with a cover, so the corner fork can use it over part of an edge.
- Proof: a bound from above on how far the extent stands across, decided not past the band. Today's means are the cover's range, or the tilt bound (section 2).

**At a vertex on the plane, in this order:**
1. **Every point of the face within the band (`AllZero`), whatever its kind:** it goes with its material.
2. **Knife edge, asked only of a wall whose material is outside it** (its sense bit): is the wedge between plane and wall at the vertex a tangency?
   - The meter is check 4's (PR 9727): the greatest parting `max (sin θ·s − ½|κ|s²)` over the wall's run, taken in the direction the plane leans across the wall.
   - Tangency refuses `KnifeEdge`; in band refuses; a crease is silent.
   - At a cone's apex, read it along each bounding ruling that lies on the plane.
3. **Rule (b), an entry on the plane with both neighbours on `S`:**
   - A corner edge goes by its own wedge, as today.
   - A smooth edge, or a divider whose descent did not resolve, asks `AllOnSide(S)` of each flanking face. All held: `S`. Otherwise refuse, as a disagreement if a known point stands across, else in band. No default.
   - A wall held to `S` that has a bound read across refuses too.
4. **Otherwise nothing is asked of the face.**

**Where it is written:** the claim in geom-core's README beside the other three; the order above as a clause in topo's README, which `rules.rs` cites.

## 2. What in A's report moved me, and what did not

**Moved**
- **The named claim.** A's reason holds: the type has to hold its side. I had already said it must not pass as "in the plane", which concedes it is not an `AllZero` in use. The corner fork's need settles it.
- **The tilt bound as a second proof.** On a cylinder, a cone nappe or a sphere, tilt times far distance bounds how far the face stands across. It serves walls trimmed by a spline edge, whose cover can be loose. One correction: today's number omits the vertex's own offset from the plane, up to ε, and the bound must add it.

**Not moved**
- **"Knife edge is `AllOnSide` with the material across."** A pinned row refutes it.
  - The row is `a_plane_along_a_reflex_flat_to_wall_edge_cuts_through`: a D-shaped hole, with the plane at 45° through the edge where flat meets wall.
  - The hole's wall lies wholly above the plane and its material is below, so A's rule refuses `KnifeEdge`. Today's answer is right, with pinned volumes.
  - One-sidedness cannot tell a tangent touch from a transversal touch at the face's trim. Only the wedge can.
- **"`SomeNonzero` across gives opposite `S`."**
  - A's example is the far seam end standing across. Then the seam is not on the plane, its far vertex gives its side, and the default is never reached.
  - On a convex wall the pattern cannot occur (derived). Let the plane hold the ruling, turned by θ. A point at distance `s` across stands `θs − ½κs²` over the plane. If that has already gone negative at the neighbour, it stays negative further out.
- **A crossing wall needs `SomeNonzero`.** With the default gone, no reader acts on it. The requirement only refuses small oblique walls.
- **The join reads the reduction's claim.** The claim exists only where rule (b) asked for it. An entry with mixed neighbours goes `Below` by convention, which can put a tangent chord in a grazed wall. Keep `wall_section`. What its class holds is already an Open item in geom-core's README.

**Moved by PR 9727, not by A: the knife edge's lever.** I had proposed `folded_lever_arm` because check 4 used it; my reason was "ask what tier 3 will ask of the result", so I follow check 4.
- For a turn about a ruling, the greatest parting is the depth by which the wall passes the plane. That is what the section table's tangent row reads, so the two should no longer disagree there.
- For a tilt along the ruling the curvature is zero and the parting is tilt times run. My round 1 false refusal, a hole tilted in band at the vertex and out of it at the far end, disappears.

## 3. My round 1 arguments

| Argument | Now |
|---|---|
| Two readers need two readings | Stands; the D-hole row shows it |
| Bend equals the sense bit on cylinder and cone | A agrees no bend is needed, and compares the side with the material's sense. Same answer; the bit costs no decision |
| No fourth claim needed | Withdrawn |
| Knife edge at the curvature-folded lever | Replaced by check 4's meter |
| The default has no case | Stands, not answered by A; now argued for convex walls |
| No claim for a crossing wall | Stands, not answered |
| In-band curved patch goes with its material | Stands, below |
| Apex knife edge at the ruling's far end | Still `unsure` where the star cut the ruling: only the corner's arm is read. Enough to refuse |

**The curved patch wholly in the band goes with its material (`likely`).** A would refuse because the later stages were not traced. I traced part:
- If the rest of the body lies on that side, no null edge is minted, so the join has nothing to connect.
- If the body is also cut elsewhere, the patch borders a section face along an edge within the band of both. I did not trace that to the end; a failure there should be a typed refusal at the finish or tier 3.
- The act needs every point within the band and the material's side, and the claim gives both. A refusal by kind would need a reason of its own.

**The five poses are otherwise as in round 1.** The eight pinned poses land whole. Newly refused: a plane that passes a hole's wall by no more than ε in depth, where the vertex reading today can call it oblique. Count these; I expect nothing for Ev under PR 8299.

## 4. What still separates us from A, as questions for Ev

1. **Is a knife edge a fact about the wedge the cut leaves, or about the face lying on one side with its material across?** I say the wedge. The D-hole row may settle this without Ev; I would put it to A first.
2. **Where both neighbours of a smooth edge on the plane lie on `S` and a face is not shown to stay on `S`, should the split refuse, or cut there because some known point of the face stands across?** I say refuse.
3. **Must a wall that merely crosses the plane be shown to cross it?** I say no: a claim is owed only where something acts on it. This follows from question 2.
4. **Does a curved face wholly within the band count as lying in the plane?** I say yes. A leans no, `unsure`.

Agreed, and Ev's to approve: the named one-sided claim, the face's region as its extent, no bend reading, no per-ruling graze, and the new topo clause.

**Confidence.** `Sure`: the D-hole counterexample, by geometry and the pinned row. `Likely`: the default's emptiness, check 4's meter at a vertex, the curved patch. `Unsure`: the apex at a cut ruling.

**For the orchestrator**
- PR 9727's meter is in topo's README on this tree, but a search found no function that computes it. `rules.rs`'s `edge_wedge` still folds its lever with `folded_lever_arm`, and its doc says it matches check 4. It should follow whatever door check 4 gets, and the knife edge should call the same door.
- Check 4 reads across an edge. At a vertex with no edge, the direction is the plane normal's lean in the wall's tangent plane. Where there is no lean, the parting is zero and it is a tangency. That extension is mine, not PR 9727's.

