(EMBED orchestrator) Reconciliation round 1 on the verifier-band design. Both first reports are in and recorded as delivered. Below is the OTHER designer's first report in full (it is "designer A"; you are "designer B"). You agree on the centre, and both of you corrected my framing the same way: the row's body is a valid body that reads `Embedded` on main; the 20 mm in the row is how far the faces' separation stays under ε, not the run the clause levers at (10 m); and the defect is that "beside what two faces share" is decided per cell of the walk (a band-wide tube about the shared edge) where the faces are within the band of each other out to about K·ε / sin θ, so cells in between get the distance reading. Both recommend making that neighbourhood a fact of the pair of faces, with distance asked only outside it.

Where the two reports differ or one has what the other lacks, as I read them; correct me if I misread:
1. **The ratified sentence** "A reading inside the band refuses as ambiguous, never as Holds or Violated". One report leaves it unchanged and says the code already agrees with it (the distance step answers Crosses only at Zero, at most ε; a gap in the band is declined and refuses `Sliver`), adding one sentence that defines "there". The other would change it: keep "never Holds", drop "never Violated" as clashing with the sign rule (a margin within ε is a positive claim of coincidence) and with `[tolerance.recourse]` (i), and proposes "A reading inside the band never holds; it refuses with its decision's one story". Is the sentence wrong, loose, or right as it stands? Is "at most ε" a reading inside the band for the purposes of that sentence?
2. **What was measured.** One report measured only that the filed body is `Embedded` on main. The other built the sliver with its far end 20ε deep (a reading of 2·K·ε, so the clause says it holds) in seven poses: `Embedded` in two, refused `Budget {{ Depth 40 }}` on those two faces in five. So the observed failure on main is a pose-dependent REFUSAL of a valid body, and the false `Crosses` is known only from an unmerged head. Does that change what the defect is, what the unit must pin, or the cheap first step one report proposes (between faces that meet, inside the levered neighbourhood, the exhibit arm does not offer and the pair refuses)? That step would turn a false Crosses into a refusal but leaves the measured pose-dependent refusal as it is.
3. **The zone's definition and where it lives.** "Band ÷ the pair's least parting rate, capped at the run, kept on the verdict" against "as far from what they share as their angle, levered at that distance, takes to open them past the band". Are these one definition? What is it for curved faces, at a smooth seam, at a shared vertex alone? One report says the certificate must then accept a cell that is near in that sense but does not touch the edge, and that a sign of the departure rate over the cell alone is no proof there (it needs the strip from the edge to the cell): is that right, and is it the whole cost?
4. **The alternative "never ask distance between two faces that meet"** (one report's B) against "a gap of at most ε between meeting faces always refuses" (the other's B): one option or two, and does either of you hold it as more than a first step?
5. **`[topology.census]`'s** "however thin … that neighbourhood is not a coincidence": one report leans on it and could not trace who wrote it. If you can settle its provenance through the API (the PR that added it and Ev's words there), do.
6. **Renaming `Crosses`** and wording `Crosses` and `Sliver` alike: in the fork, or a row for the gate?

For this round, send me a report in the same two sections (`## For Ev`, `## For the orchestrator`; at most 100 lines; unsigned, no model name): on each point your position NOW, what in the other report moved you or did not, and whether your own first argument is answered. Settle what you can by reading or a small probe and say what you ran (the 20ε sliver's recipe is in the other report where it applies). Do not move on a point unless the other's argument is one you cannot answer. If a point is a real split, state it so Ev can rule. Do not look for the other designer's session or files. Send with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then end your turn.

===== DESIGNER A, FIRST REPORT =====

## For Ev

**Recommendation (likely): the sliver is a valid body. It passes every check on main today, and it should keep passing.** The question as filed goes away. What the issue really shows is something else: the check decides per subdivision cell where it stops reading the angle between two faces and starts reading the distance between them. Because of that, one shape can pass in one pose and be refused in another. The fix is to make "beside what two faces share" a fact of the pair of faces, not of a cell.

**1. Premise check (sure on the measurements, likely on the meaning).**
- The body: a 1 mm edge shared by two flat faces that open at 5e-8 rad and run 10 m.
  - The faces are within ε (1e-9 m) of each other for the first 20 mm from the edge.
  - They are within the band K·ε (1e-8 m) for the first 200 mm.
  - At the far end they are 500ε apart.
- `[topology.tiers]` as you ruled it on PR 7456 levers the angle at the narrower face's run: how far that face runs out from the shared edge before it ends.
  - Both faces run 10 m, so the reading is 10 m × 5e-8 = 500ε, well past the band. The pair holds.
  - The clause's "a reading inside the band refuses as ambiguous" never applies to this body.
  - The 20 mm figure in the issue is how far the two faces' *separation* stays under ε. That is a fact about the gap between them, not a run of either face.
- Your PR 7095 test (could geometry that is ε off cause trouble here?) says no. Planes that are ε off over a 10 m reach tilt by about 2e-10 rad, far below 5e-8, so the wedge can neither close nor turn inside out. This is a sharp knife edge, and every knife is within ε of itself near its edge.
- **Measured on main (`18fa612a7`):**
  - Tier 3 passes the body.
  - The embedding check reads Embedded, with the same counts in 7 rotated poses.
  - The dispatched unit's branch (`embed/verdict-read`) also reads Embedded, with a run of 10 m.
- The "Crosses" verdict came from an unmerged head of PR 7334 (an approach since removed). It was a **false rejection**: the distance test applied to two faces that meet, 9.6 mm from their shared edge.
- So tier 3, the clause and the test that asserts the body valid are all right. Two texts are wrong:
  - main's embedding test, which says it "pins a reading known to be wrong" and predicts a flip;
  - the issue, which reads the 20 mm as the run.

**2. What the issue points at (measured).**
- The engine reads a pair of cells through the angle certificate only while the cells' bounding ball touches the shared edge (`injective::Local::of`). Smaller cells clear the edge and fall to the distance test.
- But two faces that meet at a small angle θ are within the band of each other out to K·ε / sin θ from the edge. The clause says the check "cannot ask for distance between what meets" there.
- The clause already forbids levering at "a cell of the question's own subdivision, which shrinks as the walk cuts". The same shrinking now decides *where* the angle reading applies.
- **Measured:** the same sliver with its far end 20ε deep. Its reading is 2·K·ε, so the clause says it holds.
  - It reads Embedded in 2 of 7 poses.
  - In the other 5 it is refused on those two faces for hitting the subdivision depth limit (40).
  - At 25ε and deeper, every pose passes.
- So whether this body passes depends on the walk, against your rule "whether a body passes is the shape's". All three outcomes the issue lists (Embedded, Crosses, refused) can come from one shape, depending on which cells reach which test.

**3. The answers, as final states.**
- **A (I lean here). "Beside" is a fact of the pair, kept on the verdict.**
  - It is the zone around what the faces share where their parting is still within the band: band ÷ the pair's least parting rate, capped at the run. For flat faces that is K·ε / sin θ, which is 0.2 m for this sliver.
  - Inside the zone only the levered angle reading speaks. It holds, refuses in band, or finds the faces on the wrong sides of each other (a real crossing).
  - Outside the zone, distance is asked. There a gap within ε is a real coincidence, for example a face that curves back and touches the other.
  - What this makes true: a meeting pair passes or fails on its shape alone, and "Crosses" between faces that meet appears only where they really come back together.
  - What stays open: for curved faces the least rate has to come from tier 3's per-edge facts. I am unsure the formula above is the final one. Reversible.
- **B. Never ask distance between two faces that meet.** Every pair of their cells is read by the angle reading. This is simpler and still never accepts a bad body. The cost is that a face curving back to touch the other gets the angle's message and fix ("open the angle") where the right fix is "move the faces apart there". PR 7319 allows a different rejection, so B is sound, just less true to the shape.
- **C. Keep the per-cell rule and only align the wording.** I reject this: a valid body is refused in some poses.

**4. Ratified text I would change.**
- "A reading inside the band refuses as ambiguous, never as Holds or Violated." An agent wrote this in PR 6308's summary; your approval there was "mostly looks good", about running the check on ordinary f64 builds.
  - Keep "never Holds".
  - The "never Violated" half clashes with the kernel's sign rule, under which a margin within ε is a positive claim of coincidence (`Sign::Zero`).
  - It also clashes with `[tolerance.recourse]` (i): a decision's exactly-on and in-band refusals tell one story anyway.
  - Proposed: "A reading inside the band never holds; it refuses with its decision's one story." (Likely.)
- Under A, the clause's "beside what two faces share" gains its definition: the pair's zone, never a cell. This refines your PR 7456 text, so it is your call.
- Two fixes that need no decision:
  - The verifier's doc says "a separation in the band is a coincidence". The code treats a separation within ε as a coincidence and refuses one between ε and K·ε as undecided; the doc should say that.
  - You asked on PR 7319 what "Crosses" means. It witnesses two points of the surface at one point in space; I would rename it to say the surface meets itself. (Unsure; low stakes.)

**5. What a user reads.** Under A this body reads nothing, because it passes. The message follows the decision, never the code path that reached it:
- A real sub-band wall between faces that meet (for example a strip 1e-7 m wide at a sine of 5e-5) gets the angle's story: "faces A and B part by only m across the narrower one's r from edge E; open the angle or widen the face".
- Pieces that don't meet and come within the band get the distance story.

**Consequences of A:**
- The contact9 tier-3 assertion stays, and the embedding test's doc is corrected.
- The 20ε sliver is pinned Embedded in every pose.
- The planned unit that switches to the narrower face's run (`embed/near-run`) should not flip this row; it reads 10 m either way.

## For the orchestrator

- **Errors in the brief and the row:**
  - "The verifier answers Crosses" is not true on main: it read so only at `5953a2a38`.
  - The question itself reads Embedded on main too, not only tier 3.
  - The row's section "the finished-body clause does not admit this body" misreads the run: the narrower face runs 10 m.
  - Main's test doc (`the_sector_slivers_meet_is_certified_by_the_reach_lever_once_its_faces_are_read`) calls the reading wrong and predicts a flip under near-run. `embed/verdict-read`'s version of the doc already corrects this.
- **How I measured:** a scratch crate in my scratchpad, not committed, with path deps on `topo` (test-support) at `18fa612a7`.
  - It builds the contact9 `∩` (block ∩ mapped-cube wedge, both rotated by one motion), then runs `validate_geometric` and `clearance::embedded` with `StrictlyPositive`, depth 40 and 65,536 pairs.
  - Poses tried: z by 0, 0.3, 1.1; x 0.7; (1,2,3) 0.9; y 2.0; (3,−1,2) −1.3; (1,1,0) 0.5; (2,−3,1) 2.5.
  - Far-end dip 500ε (the test's own setting): Embedded in all 7 poses, 9 splits and 13 certified.
  - Dip 20ε: Embedded with 130 and 146 splits at z 0 and z 0.3. `Refused(Budget{Depth 40}, 8v7, 9v3)` with 274–280 splits in 5 poses. One pose's boolean escalated.
  - Dip 25, 30 and 40ε: Embedded in all 8 poses, 9 splits.
  - Dips 12 and 15ε, and one pose at 20ε, escalate in the boolean itself (`plane_eq_parallel`, `bool_vertex_face_side`, margins 5–8e-9). That is the boolean's own band, not this question.
- **Not checked:** I did not trace the 20ε depth refusals cell by cell. The claim that they pass through `Local::of`'s per-cell "near" and then the in-band distance test is read from the code (`clearance.rs`, the touching block in the sweep; `injective::Local::of`), not traced. Likely.
- **To file (EMBED, P1, a design question):** whether a pair of faces that meet passes depends on the pose. The 20ε sliver passes in 2 of 7 poses on main. The pin is that sliver across the 7 poses.
- **Census:** the issue's "Not this row" counts census crossings of the same shape (a seam between faces a small dip apart). Under A some of those may be false Crosses; worth re-measuring when A lands.
- **Provenance:** "refuses as ambiguous, never as Holds or Violated" first appears in commit `2832ce48f6` (PR 6308, agent-written; Ev: "mostly looks good"). It was restated in PR 7456's example table ("refuses, as ambiguous"), which Ev approved for the refusal, not for its wording.
