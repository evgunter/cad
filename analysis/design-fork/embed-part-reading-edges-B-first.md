## For Ev

**Decisions asked of you (likely on each):**
1. **Near the other face's edge.** Keep the promise as written: a part more than the band from the face clears. Change the code that keeps the promise from being met. Placement (the test of whether a patch of the other face's surface lies outside its trim) should decide "outside" once the trim edge is clear of the patch by the edge's own certified error, at most ε, not by the band. The flap main certifies then passes. A gap that lands within that error of the band's edge is refused as ambiguous, naming the part, the face and the gap, never by budget.
2. **An edge that meets what the two faces share.** Ask it from the first point where it is decided more than the band from the other face, onward. A stranger (a boundary part touching nothing shared) is then the case where nothing comes before that point.
3. **Two sentences the implementer could not build.** Its wholeness reading is the design, provided its refusals are typed honestly. The flat-face formula sentence is not a bound past the edge's end and should go.

**Terms.**
- *ε*: the model's precision, 1e-9 m. *Band*: ε to K·ε (1e-8 m). A reading inside it refuses as ambiguous.
- *Part*: a stretch of one face's boundary asked its distance to the other face. *Stranger*: a boundary edge or vertex touching nothing the two faces share.
- *Neighbour edge*: a boundary edge that starts at a vertex the two faces share.
- *Cover*: the patches of the other face's surface the distance is bounded from below over. Patches decided outside the face's trim are dropped; undecided ones are kept.
- *Placement*: the reading that decides a patch inside the face, outside it, or undecided, by checking that the face's edges stay clear of the patch.
- *Certified error*: how far a stored edge curve is proved to lie off its surface, at most ε for a valid body.

**1. Near the trim.**
- **What the window is evidence of (sure, from the code).** Placement decides an edge clear of a patch only when the gap passes the band. So a strip about one band wide along every trim is never dropped, at any depth.
  - A part between one and two bands outside the trim reads at most its gap less one band, and never clears.
  - The walk's own distance reading between pieces that do not meet stands on the same placement, so it has the same window.
- **This is a resolution chosen ahead of the decision.** `[tolerance.measure]` forbids exactly that: "any bound a kernel decision stands on … is refined against that decision, never to a resolution chosen ahead of it."
  - Placement needs a margin only for how far the stored edge may lie off the surface, its certified error. The band is the verdict's threshold, not placement's.
  - It is not, as the PR 8452 body put it, a limit of reading distances: a nearest point was never what closed it.
- **Answers as final states:**
  - **A (recommended): placement margin = the trim's certified error.** "More than the band clears" holds to the model's own precision.
    - The flap (1.5 bands out, certified by main) clears.
    - What remains is a gap within the trim's error of the band's edge. The bound then rests at the floor no refinement removes, which is a refusal as ambiguous with the gap (`[tolerance.measure]`'s floor).
    - The walk's distance reading loses its window too.
    - Cost does not go away. It still grows as part length ÷ (gap − band); `[tolerance.measure]` permits that, and the gate's budget ends it with a typed refusal.
  - **B: keep placement; promise two bands near a trim.** It refuses a body main certifies and adds a second factor beside K. It writes a code margin into the clause. Rejected.
  - **C: keep placement; add a special case reading parts against the trim edge.** It patches one reader and leaves the walk's window open. Rejected.
- **Reversible:** yes; it is one margin in one door.

**2. An edge that meets what is shared.**
- **The evidence (likely).** The clause concedes geometry: "beside what two faces share they are within the band". But it chooses what to ask by incidence: whether an edge touches a shared vertex. These disagree for an edge that leaves the band and comes back.
  - A straight neighbour edge cannot come back toward a flat face. A curved one can.
  - Once no length gates the certificate, a returning stretch inside a cell that holds the shared vertex is certified with no reading of its distance at all.
- **A (recommended).** Concede each neighbour edge only up to the first point where it is decided more than the band from the other face. Ask the rest as a part.
  - The census's "its extent is not a number the census reads" still holds: nothing reads where the band ends; the reading finds a point that clears and cuts there.
  - Measured on a synthetic case: the rest refuses at about half a band, by name.
- **B: leave it legal.** That reads `[topology.census]`'s largest-distance rule for meeting cells as settling it. But the same near-contact is then refused or certified by curve kind, which contradicts the stranger rule's own reason. Rejected.

**3. The two sentences.**
- **Wholeness.** "Neither face lies wholly within the band" is a claim that some point of the face clears. Any one witness point decided more than the band from the other face settles it; the farthest point is only the best place to look. The implementer's reading is the design if, and only if:
  - it refuses *as wholly within the band*, naming the face and gap, only where every point of the face is decided within the band;
  - "no witness found" is a typed budget refusal, not that finding.
- **"Between flat faces it is its run … times the sine."**
  - It is the distance to the other face's plane, a bound from below on the distance to the face, as the implementer says.
  - It is that only when the run is measured from the shared edge's *line*. Measured "from what they share" with the far point past the edge's end, it is no bound at all (the tongue).
  - The plane distance needs no run and no angle.

**Ratified text** (`[topology.tiers]`, all agent text you approved on PR 8452):
- **Neighbour edges.** Old: "each part of either face's boundary that does not meet what they share (an edge with no vertex on it, a vertex off it)". New: "… does not meet what they share (an edge with no vertex on it, a vertex off it), and the rest of each edge that does, past its first point decided more than the band from the other face".
- **Wholeness.** Old: "A face with no such part is asked the distance to the other face of its point farthest from what they share, which between flat faces is its run, …, taken as one from a right angle on." New: "A face with no such part is cleared by a point of it decided more than the band from the other face, and refuses as within the band only where every point of it is decided so."
- **Near the trim:** no clause text changes. The limit in PR 8452's body ("a part between one and about two bands from the other face's edge … is refused") is withdrawn as a placement defect, not a limit.

**What you would be accepting:**
- One margin in the shared placement door moves from the band to the trim's certified error, for every reader of that door, the walk's distance reading included. More patches are decided outside and fewer are kept; the refusals they caused stop.
- A returning neighbour edge now refuses by name. With the lever removed it would otherwise go unnamed or be certified.
- No change to your PR 7994 rule: cells of the two faces still only clear.

**Not settled, and what would settle it:**
- The cost near a trim after the fix. Re-run the probe's fringe and cost rows with placement at the trim's certified error.
- A real body with a neighbour edge that returns into the band. A plane face bounded by an arc, built by extruding a profile with an arc, then run through the walk with and without the lever.
- Whether a face's *interior* can return into the band inside a certified cell. By reading, a certificate holding the shared cell proves its piece only moves away from the other face's surface, so no. Not run.

**Confidence:**
- The window comes from placement's band margin: sure.
- A's soundness: likely. It rests on edges being within their certified error of their surface, which `[tolerance.residuals]` already requires.
- Decision 2: likely.
- Decision 3: sure.

## For the orchestrator

**Read** (no build, nothing run): `crates/topo/src/cell_region.rs` on main.
- `Ball::clear_as` decides `distance − reach` at the caller's `band`, and only `Positive` clears. Both `clear_of_point` and `clear_of_arc_as` go through it.
- The module doc says every undecided cell is kept.
- So a patch is dropped only past one band; that is the measured (10ε, 20ε] window, from the code.

**Also read:** `[tolerance.measure]`'s last sentence and `[topology.census]` on main; PR 8452's comments (Ev accepted the window as a stated limit, "ok cool", on the explanation that a nearest point would only narrow it); the M5 log entry.

**For the unit(s):**
- **Placement margin.**
  - Pass placement a margin of the edge's certified error, or ε where none is held, as its own band, separate from the question's band. Do this in `cell_region_lifted` / `Ball::clear_as` for every caller.
  - The station's point-in-face placement keeps its own margins.
  - Check whether `Band::enclosure_sign()` plus the error, or a band built from ε, is the right type.
- **Refusal at the floor.** A part whose enclosure straddles the band at the floor refuses as ambiguous, carrying the enclosure (`Sliver` with the gap). It is not `Budget`.
- **Rows to pin:**
  - the flap clears;
  - fringe rows at 1.05, 1.5, 3 and 5 bands clear;
  - 0.5 and 1 band refuse by name;
  - a mutant restoring the band margin turns the flap red.
- **Neighbour edges.**
  - Cut each neighbour edge at a point decided more than the band from the other face, found by searching outward from the shared vertex. Ask the rest through the part reader.
  - If no such point exists, the edge stays conceded, as tier 3's wholeness and the certificate cover it.
  - Needs a curved-edge fixture.
  - The lever-removal unit's row should wait on this.
- **Wholeness.** Witness search toward the far side.
  - Clears on a decided witness.
  - Refuses as in the band only on an upper bound over the whole face.
  - Otherwise a typed `Budget`.
  - Drop the flat-face formula, or compute the witness's plane distance directly.

**Measurements that would decide:**
- The probe's fringe and cost rows re-run with the placement margin changed. That decides A against the stated limit, and shows the cost after the fix.
- The flap on that branch.
- Whether any sweep or tour pair changes verdict under the new margin, at three ε values.
- A plane-with-arc neighbour-edge body through the walk with the lever removed: does the certificate pass it unnamed?

**Unchecked:**
- The provenance of the band in `clear_as`. The clone is shallow; run `git log -S'decide(row, Margin::of(distance - self.reach), band)' --all` in a full clone, and if it was a ruling of Ev's, my point 1 changes it and must say so.
- That main certifies the flap. That is the asks lane's run, not re-run.
- `[tolerance.residuals]` bounds an edge against its own description. Whether every caller holds the edge's error against the *face's* surface needs checking where placement reads it.
- The face-interior claim in "Not settled".
