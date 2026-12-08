## Round 4 answers

**1. Your reading of the shared final state is right. MEET.** One correction to the other designer's round 3 For Ev: it still describes me as holding the walk-triangle statement, but I moved to the boundary-point statement by surface in round 3. No choice between designers is left on the chord rule.

**2. I sign the longer round 3 texts, with "for good", as written. MEET.**
- *Rim chords use the face's grid step* gains: "On a plane, cylinder or cone face no boundary point stands past a chord of the same face: the triangle of the chord and the point is not wound against the face, by the one fold read. Such a face unrolls flat, so a point past a chord, its foot strictly inside the chord, is a boundary that crosses itself in its face, and no triangulation of it is wound outward. There the chord takes a point at that foot, until none does. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- *The lattice keeps clear of the boundary* gains: "The surface between a boundary chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's. A point the lane placed that the triangulation joins to a chord it stands past is taken out for good, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

**3. If the read comes back not folded, I keep the surface list. MOVED** (from "strike it" in round 3). The list's reason is the unrolling: on a plane, cylinder or cone a point past a chord is a boundary crossing itself, so the rule is true of the mesh there. That does not depend on the half-tube read. A torus or sphere face then has no stated reason to be cut, and rule 1 and the named refusal still cover it. So the two designers do not differ here, and Ev has no conditional to decide.

## For Ev

**Decision asked.** Approve two additions to `[mesh.sizing]`, one under each of two bullets you approved earlier: "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966). Both designers recommend the same text. Confidence: likely.

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of a face between a chord and its arc is that chord's *lens*. The face's chart counts it as inside the face; the mesh's boundary leaves it outside.
- A point in a lens, joined to its chord, makes a triangle that faces into the surface. That is the fold `[mesh.winding]` refuses.
- It happens when a chord's sag reaches across the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ. Nothing in the mesher knows the lens today.

**The rules.**
1. **A point the mesher placed that stands past a chord** (the thin torus) is taken out for good, and the face is triangulated again. No point is added.
   - Today's cure adds the folded triangle's centre, which is past the same chord and nearer the rim, so it can never succeed (computed, sure; measured as 18 and 31 rounds walking onto the rim).
   - A face that meshes today is untouched (sure).
2. **A boundary point that stands past a chord of the same face, on a plane, cylinder or cone face:** the chord pass cuts that chord at the point's foot before any face is meshed.
   - These surfaces unroll flat, so such a point means the face's boundary crosses itself, and no lane could mesh it outward.
   - The rule holds whichever lane meshes the face, including a chamfer with a slot or hole through it, which today would refuse.
3. **A triangle of boundary points alone that still faces inward** (for example a tube thinner than its rim's sag) refuses at once under its own name: the chords are the cause, and δ is the lever.
4. **The centre cure stays only for folds with no boundary chord** (beside a sphere's pole).

**What it does to meshes.**
- Rims change only where a point is past a chord. On the measured frustum at δ 0.0728 the large rim goes from 9 chords to 12 (15° to 40° wide), and the small rim keeps its 8. Elsewhere nothing moves.
- PR 8752's question is unchanged: the walked cylinder's quarter turn still binds.
- The clearance box and its planned move to 1/2 are untouched. 1/2 would not reach a lens, which is as deep as the rim's sag.
- Both additions can be reversed.

**Measured.**
- The shallow frustum folds at three chords (135°, 180°, 225°), exactly as computed.
- A flat shoulder ring with the same radii refuses on the planar lane at the same δ, under a crossing-boundary error. So this is not the cone's defect alone.
- The defect is narrow: 3 δ of 42 on that ring, and only when the large rim has 9 chords or fewer.
- On the N = 5 torus only the nodes under chord middles are past their chords. Rule 1 takes out two.

**Still being measured** (all expected to agree):
- the frustum with its large rim split by hand at the three points (expected: meshes, closed);
- the traced thin-torus cell, and the N = 5 face, with their folded nodes left out (expected: both mesh);
- one fold read across a torus half-tube. Either answer leaves the rules as written.

**Not chosen, and why:**
- **Drop such points before triangulating.** The only workable test also flags points across a thick tube, and it moves meshes that are fine today.
- **Cut every surface.** On a torus a far rim's point reads "past" at any tube thickness, which is not a crossing. That would cut thick tubes that mesh today.
- **One shared chord count for both rims.** It densifies a taper's small end and would change PR 8752.
- **Finer even counts.** Up to 71 chords where a cut adds one to three points.
- **Keep the centre cure, or refuse naming δ only.** The cure cannot succeed, and a refusal alone turns away everyday chamfers that a cut meshes.

**Confidence.**
- Two causes, two homes: likely.
- No lane can mesh the frustum's boundary: sure for the flat ring (measured), likely on the cone.
- Rule 1 mends the traced torus cells and the N = 5 face: likely, measurement running.

## For the orchestrator

- **Converged** on the rules, the scope by surface, the wording (the round 3 texts with "for good"), and keeping the surface list whatever the half-tube read gives. The other designer's round 3 For Ev still shows a chord-rule choice between designers; it is not one any more.
- **The code's to decide:** the new variant's name; whether removal rounds share `MAX_FOLD_ROUNDS` or are bounded by the points placed; whether a correction tries its other free side; an exact decision for a foot within rounding of a chord's end, so an aligned rim is not cut by a rounding.
- **Measure before building:**
  - rule 1 on the 12 fold-round faces and on the 72-cell pole map;
  - the cuts made over the suites (zero expected on bodies that mesh today);
  - correction points removed;
  - the cuts' termination where two arcs both bow into a planar face;
  - the other designer's hole-inside-a-lens planar body, which may be a row of its own.
- **Docs to change with the code:**
  - `FoldedTriangle`'s doc and Display text ("a finer δ may clear it");
  - `trimmed.rs`: the census comment, "gets a point inside it", "indices only grow";
  - `chords.rs`: "a pure function of …";
  - `planar.rs`: "corrupt input geometry" for a crossing constraint, which a valid body reaches.

