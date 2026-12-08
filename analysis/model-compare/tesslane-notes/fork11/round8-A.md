# Round 8 reply (fork 11: the rim-chord fold)

Nothing run. "Computed" is by hand; "read" is the checkout or the lane's 7d and 7g.

**1. One text for the second bullet.** MEET: I sign the other designer's, as written.

"A point the lane placed that a triangle wound against its face joins to two boundary points is taken out for good, and the face is triangulated again; no point is added for such a fold. The two boundary points are fixed by the chords both faces share, so the lane's point is the one corner this lane can change. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a triangle from the chord to a point there is the plainest such fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

Its reason is true of every such fold. Mine claimed a geometry (a longer side has a lens too) that I computed on one cell only.

**2. The pole.** MOVED to the named exception, with one sharpening; HOLD "comes back" for anything else.

- **If a sphere face that meshes today refuses under the wider rule**, the sphere arm keeps the centre cure, for the whole arm, as a debt written beside `MAX_FOLD_ROUNDS`. It ends with `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart`. It is stated by arm because "at the pole" is not something the code can decide. The cause there is the arm's plane, which already has its row.
- **If one of the two cone faces regresses**, that has no known cause, and it comes back to the designers.
- **For Ev, one sentence:** "One measurement is running: sphere faces beside a pole mesh today only after the old cure's rounds, and the new rule takes a point out there instead. If any of them then refuses, the sphere lane keeps the old cure, named as a debt, until its own filed fix lands; nothing else in the decision changes."
- **A gap in the run.** The lane's hack keeps the centre cure for "any other fold", which includes a fold of boundary points alone. Item 3 refuses those at once. A chord along a meridian joined to the pole vertex is such a triangle, and it is a tie. Unless the run also refuses those, or counts how many the centre then mends, item 3's effect at the pole stays unmeasured.

**3. 7g.**

**(a) The first addition as signed cures it** (`likely`, computed).
- All eight of the hole's chord points are boundary points of the planar face. They stand 0.96 to 0.98 from the axis, against the outer chord's 0.924, with feet inside that chord.
- One round cuts the chord 0°–45° at their feet. Two hole points share the foot at 22.5°, so there are seven feet, from 21.909° to 23.091°.
- The outer rim then has 15 points: seven within 1.2° of azimuth, two pairs of them 0.004° apart. The cylinder wall shares them. Those triangles are thin but far above rounding (chords of 7e-5).
- Between the end feet the outer polygon passes 0.99999 from the axis, so every hole point is inside it. The two hole points at the end feet's azimuths sit at chord ends, at 0.970.
- No second round: the two long chords left (0°→21.9° and 23.1°→45°) have no hole point strictly under them.
- Cost: a hole in a lens puts every one of its azimuths on the outer rim, where two cuts would do. That is bounded by the hole's own chord count.

**(b) The wording changes: the reason, not the rule.** The first bullet's addition, as I would now sign it:

"On a plane, cylinder or cone face no boundary point stands past a chord of the same face. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read) with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Such a face unrolls flat, so a point past a chord there lies outside what the chords bound: two loops cross, or one lies outside the loop that holds it, and no triangulation of that boundary is the face's. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."

**(c) Yes, a refusal is owed now, and it is the detection half of the cure.**
- `tessellate` returns `Ok` with a mesh that `check_mesh` rejects. That is the one thing this project does not allow a lane to do.
- **What it reads.** The chord rule's own test, on plane, cylinder and cone faces: any boundary point past a chord of the same face with its foot strictly inside. It runs in the chord pass, before any face is meshed.
- **What it answers.** Item 3's variant: the face's chords do not bound the face at this δ, and δ is the lever.
- **What that does today.** It turns the filled hole into a true refusal. It also gives the flat ring and the frustum their true name in place of `Triangulation` and `FoldedTriangle`.
- **Then the cut lands** and the refusal becomes a backstop. Detection first, cut second, in one place.
- **Not measured.** A cone face on the chart arm with a small hole in a rim chord's lens. Its triangulation runs in the unrolling with the same even-odd fill, so it may fill the hole the same way.
- **7g wants its own row**, banded as a wrong mesh returned `Ok`. The lane's contrast is the evidence: correct at 0.90, `Triangulation` at 0.924, filled at 0.97.

**4. Changed lines in my `## For Ev`.**

- **Under "The defect", add:** "At its worst it is silent. A disc with a small hole inside an outer chord's lens meshes today with the hole filled, and nothing refuses (measured)."
- **Item 1 becomes:** "A point the mesher placed that an inward-facing triangle joins to two boundary points is taken out for good, and the face is triangulated again. No point is added. The two boundary points are fixed for both faces, so the mesher's point is the one corner it can change. A point in a chord's lens is the plainest case."
- **Item 2's reason becomes:** "These surfaces unroll flat. There such a point lies outside what the chords bound: two loops cross, or a hole lies outside its own face. No lane can mesh that boundary, and one case meshes it wrong."
- **Item 4 becomes:** "The centre cure stays only for a fold with at most one boundary corner."
- **Under "Measured", add:** "A disc with a hole of radius 0.01 set 0.97 from the axis returns a mesh with the hole filled at δ 1e9, 1 and 0.1, and a correct one at 0.01. The chord rule as written reads it and cuts for it (computed: the outer rim gains seven points and the hole is then inside)."
- **Add, after "What to do":** "**Sooner than the cure:** the chord rule's test lands first as a refusal under item 3's name, so that the filled hole stops being returned. The cut follows and makes that refusal a backstop."
- **"Still being measured" becomes** the one sentence in answer 2.
- **"The text"**: the first addition is the sentence in 3(b); the second is the one in answer 1.
- **Confidence, add:** "The chord rule mends the filled hole: `likely`, computed, not run."

## For the orchestrator

- **The run now going does not test item 3 at the pole** (answer 2). Ask the lane to report, per cell, any fold of boundary points alone and what the centre cure did with it.
- **Sequencing I would put to Ev as one line, not a choice:** detection as a refusal first, because main returns a wrong mesh today.
- **Seven cuts where two would do** is the cost of "all cuts of a round together". A leaner rule (cut only at the outermost feet under a chord) reads no order either. I did not check that it ends as plainly, so I leave it to whoever builds the cut, with the suites' cut count as the measure.
- **7d as the face winds** matches the closed form to the digit (−0.0703 at w 48°). Nothing changes.
