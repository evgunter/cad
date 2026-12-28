
**Verdict: APPROVE-WITH-FIXES.** Head `86d05cb9c5b`. I found no body that crosses itself and passes, and none that this change newly refuses. The fixes are to what the text claims. The tie is made for more shapes than the gate can finish, and two of those shapes refuse without being listed.

## Findings

**1. MINOR. A rim that touches a flat face with no touch line is tied, and the body still refuses.** Sure, demonstrated.
- **Body:** a rod leaning on the plate's side, touching at one rim point only, joined to the plate by a block well away from it. It is valid by construction. Six leans and radii that joined into one solid were tried: lean 0.3 with radius 0.3 and 1.0, lean −0.3, 0.8, 0.05 and 0.001.
- **Result:** all refuse after 7–11 s as `EmbeddingUncertified { Uncertified { shared: Vertex(..), arm: Departure } }`. Where I matched keys to faces, the pair is the plate's side and the rod's wall.
- **Where the text goes wrong:** `crates/topo/README.md:803` states the point touch in general. The PR body's "What it doesn't reach" and the tracker file list the gaps and omit this one, the plainest case of the tie.
- By reading, the base refused it as `EdgeFaceOffPlanes`, so it is not a regression. It needs a tracker row and a line in the list.

**2. MINOR. A touch line that ends inside a cylinder's face refuses, unlisted.** Sure, demonstrated.
- **Body:** a rod of radius 0.5, 0.55, 0.6, 0.65 or 0.7, shorter than a bore of radius 1, touching it along a ruling and joined on the far side.
- **Result:** all five refuse as `BoundaryCrossesItselfUndecided { Curved(Unreadable) }` at the line's end.
- **Cause, by reading:** `cut_whole_at` (`crates/topo/src/link.rs:3616`, filter at 3624) requires `plane_exact`.
- **Where the text goes wrong:** `crates/topo/src/link/README.md:212` says "That face's sector is its whole plane" and does not say that a cylinder refuses.
- Together with finding 1, I found no body whose touched face is a cylinder that finishes. The PR's cylinder evidence is `touch_sides` alone and refusing rows. The tracker's new title, "only for a circle's edge and a flat or cylindrical face, and refuses the rest", overstates.
- Rods of 0.8, 0.9 and 0.95 in that bore, and a pin through a thin plate's bore, refuse inside the Boolean (`CurvedPierceUnsupported`), so the gate was never asked.

**3. MINOR. The arm is described as more than the fact says.** Sure, demonstrated.
- `README.md:812` says each fact has an arm and "beyond it the fact says nothing". That reads as if it says something of the whole arm. The brief reads it that way too.
- It certifies the bend at the point and one clear point (`EdgeAlongFace::outward`'s own doc).
- I put a tilted disc's arc through a wall at 11 places, 0.05 to 0.8 m off, with the arm about 0.5 m. `touch_sides` returned two decided facts at all 11, including crossings well inside the arm.
- None became a tie, because the confirm does not read `Met`. The confirm and the question's own proof give the safety, not the arm.

**4. MINOR. A rod ending near the plate's rim refuses as `EdgeFaceFlat`, unlisted.** Sure, demonstrated.
- Radius 1/2, valid. At 1e-9 the end builds 1e-3 m from the rim and refuses at 1e-4. At 1e-6 it builds at 1e-2 and refuses at 1e-3. At 1e-12 it builds down to 1e-5.
- This follows from cutting the arm at the rim: a sagitta past the band needs about √(20 ε r).
- "Builds, in any pose" needs that qualification.

**5. NOTE. One ε (claim 4) does not hold in the tree by reading, but nothing planted passed.** Sure of the text; the bodies are demonstrated.
- `one_epsilon`'s doc (`crates/topo/src/injective.rs`) says a whole corner and a run-on rim hold place and depth within ε each. The base already tracks this as P1 (`a-whole-corner-and-a-run-on-rim-hold-place-and-depth-within-epsilon-each`).
- The PR body does not mention that its cap pairs are a new kind of body near that gap.
- I moved and turned the plate's side with the resting body's ties kept:

| pair | embedded | refused |
|---|---|---|
| plate and wall | 0.95 ε; 0.6 ε off + 0.3 ε dip | 1.05 ε, 2 ε, 100 ε; 0.6 + 0.6; 0.95 + 0.95 |
| plate and either cap | 0.95 ε | 1.05 ε, 2 ε, 100 ε; every combined case, 0.6 + 0.3 included |

**6. NOTE. An edge touch has no guard for an edge tied another way.** Likely, by inspection. A meeting on an edge tied end to end or along a span refuses by name (`EdgeMeetingOnTiedEdge`, `census/ties.rs:408`), and so does a vertex on an end-to-end edge. `edge_touch_of` (`ties.rs:512`) is not checked against `out.ties.edges`. Differing piece names should make the question refuse, not pass, but not by name. I built no such body.

**7. NOTE. The surviving mutant's check is dead code.** Sure of the survival, likely of the reason. The check is at `link.rs:6244`. Dropped, all 57 rows I ran stay green. By reading, the remainder is then judged by `one_material_tangent`, which never rests a link that still holds a seam.

## Claims that held

- **Sides.** Both ways always get one sign, since the reading is even in direction. So exchanging the two sides is an equivalent mutant (it survives), not a missing row.
- **How the fact is read.** It is keyed by edge piece, end and face. By reading, it cannot part the other way along the edge or another face.
- **The ray behind.** `clear_of` and the seam refusals leave no verdict resting on it, by reading and by the mutants.
- **Records.** Doubled records collapse to one each. By reading, two cuts at one point of an edge refuse.
- **Moving.** Three turns, and a mirror of the finished body with a further union on it, build at all three ε, at my own volume to 5e-11.
- **Bodies at 1e-9, 1e-6 and 1e-12.** Radii 0.01, 0.1 and 1.5, two rods, and a grooved rod with two lines and four ends all build. Rods sunk or off by 0.6 ε build. ±2 ε and ±100 ε refuse, but inside the Boolean, so the 2 ε and 100 ε evidence for the gate's question is the table in finding 5.
- **The changed expectation is right.** With the face–face record alone, one end of the line is named by nothing. The test keeps its landing and volume checks, and the short set keeps its own refusal row.
- **Claim 11: not slower, by reading.** The new work runs only for a circle's edge–face record. The base refuses a body holding one as `EdgeFaceOffPlanes`, while that row, unchanged, expects only `EmbeddingUncertified`. So the row has no such record. I did not time it.

## Rows and mutants

- **The PR's rows:** 57 of topo's (tie, link and `edge_in_corner`) are green at each ε. The hung rod, `face_face_touch` and touch-line files are 34 of 34 green at 1e-9, built at opt-level 1.
- **Red in topo's rows:** one side's sign turned, both turned, the arm not cut at the rim, clearness not asked, the second ray's clearness not asked, and its horns alone not asked.
- **Dropping the facts** leaves topo's rows green, but the hung rod then refuses, so sweep's rows catch it.

## Ratings

- **Idiom and structure: 4.** One confirm reader, no second one, and each match names the new `TiePoint`. The seam is a sentinel guarded in five places.
- **Test quality: 4.** Conditions are pinned singly and the mutants bite. No row takes a lone point touch, or a touched cylinder, to a finished body.
- **Honesty of docs and comments: 3.** Careful in detail, but findings 1, 2 and 4 are gaps the PR says it lists.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.

- **(Matters most) Q4/Q5, sure.** `self_ties`' doc (`census/ties.rs`, the list above the function) names each kind it ties and ends "Every other kind refuses, named". The new kind is not in it, so the list is now false.
- **(Matters most) Q4, sure.** `EdgeFaceOffPlanes`' doc and message (`validate.rs:3301`, `3387`) speak of an edge along a face between planar faces. It is now also the word for a curve touching a cone, where that is not the reason.
- **Q4, sure.** `PointTies::meetings` (`clearance.rs:7598`) now holds touches and circles. Its doc still says "each line edge … to another". The docs of `cuts` and `pieced` also name only meetings. I would sweep the other uses of "meeting" there.
- **Q7, likely.** `edge_touch_of` throws away the confirm's findings (`&mut Vec::new()`) and falls to the slit path. An undecided touch is then named as a slit off planes.
- **Q7, unsure.** `sides: [EdgeAlongFace; 2]` stores two outward signs that can never differ. One sign and two arms would say so.
- **Q1, unsure.** The touch loop in `boundary_of` closely copies the tangent-meeting loop above it. It is small now, but a third kind would make a third copy.

## Not checked

- The merge base was not built. "Not a regression" is by reading.
- The PR's 15-test table, the fast sets, clippy and the doc gate.
- The PR's sweep rows at 1e-6 and 1e-12.
- Two lines ending at one shared point as a body: my stepped rod refuses in the Boolean.
- Circles bounding a face with a hole near the point.

Tracked files are restored and `target` is deleted. My `scratch-*` scratch files remain in `(scratch)`.
