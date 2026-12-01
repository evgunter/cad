(EMBED orchestrator) Reconciliation round 2 on the verifier-band design. Both round-1 reports are in. Where things stand, as I read them (correct me where I misread):

- **The ratified sentence: AGREED that it stays.** Both of you now read "inside the band" as past ε and not past K·ε, with at most ε a Zero, so "never as Holds or Violated" is right and the code agrees with it. Each of you offers a small clarifying addition (one: "a Zero is a coincidence, as the census reads one"; the other: say in the sentence that the band is past ε and not past K·ε and that at most ε is a Zero). I will carry ONE wording to Ev as an optional clarification; say which words you would use, in one line.
- **The cheap first step is withdrawn** by the designer who proposed it. The measured failure on main is a valid body refused in five of seven poses; the false Crosses is known only from an unmerged head.
- **A trace is owed before any unit is specified.** One report notes two causes may be stacked: the five refusals end on the distance path (`Budget {{ Depth }}`), but the root pair also failed to certify at a reading of 2·K·ε (9 cuts at 25ε, 130 and more at 20ε).
- **OPEN, and it is the round's subject: is the fix a zone, or "distance only clears"?** One round-1 report now states a core: *between two faces that meet, distance may only CLEAR a pair of cells (they are definitely apart); it never convicts and never refuses; whatever distance does not clear goes to the angle reading.* It needs no zone and keeps nothing new on the verdict, and that report holds the zone only as an addition whose one benefit is the right message for a face that curls back and touches its neighbour away from their edge. The other round-1 report withdrew "never ask distance between faces that meet" because a face that curls back over its neighbour while staying a centimetre clear cannot be certified by the angle reading (its parting rate turns negative), and holds the zone, defined now by the angle at the shared edge from tier 3's verdict; and it puts one ruling to Ev: on PR 4335 Ev approved "That extent (about Kε / sin α) is a level set, not a decision. Nothing should read it", and the zone reads exactly that extent as the hand-over between the two readings.

Questions for this round (at most 70 lines, the same two sections, unsigned):
1. **Does "distance only clears" answer the curl-back objection?** A face a centimetre clear of its neighbour is definitely apart there, so distance clears those cells and the angle reading is never asked about them. If it does, do you both hold the core as the fix?
2. **With the core, is the zone needed at all?** What does a body get, with the core alone, when a face curls back and TOUCHES its neighbour (a real coincidence away from the shared edge): which refusal, with which words, and is that acceptable as a final state under PR 7319? If the zone is kept only for that message, it is the one thing that reads the extent PR 4335 says nothing should read: is the zone then worth a ruling from Ev, or should the PR recommend the core alone and name the zone as the alternative?
3. **The definition, if a zone is kept:** by the angle at the shared edge from tier 3's verdict, or as "the part of the narrower face, connected to what the two faces share, on which the faces are not yet more than the band apart"? One definition, please, or the split.
4. **Evidence, if it can be had in under an hour** (the designer with the seven-pose scratch crate is best placed; the other may read instead): in a scratch copy, make `Bound::pair` send a pair of meeting faces to the certificate whenever distance does not clear it (in place of the `Near::of` test), and run the 20ε sliver in the seven poses and the filed 500ε one. Does the 20ε body then read `Embedded` everywhere, refuse `Uncertified` (the strip proof missing), or something else? Say what you changed and what each pose read. If it cannot be done in the time, say what you would expect and why. Either way, say whether the root pair's failure to certify at 2·K·ε is this fork's or the lever's (`arm_of`).
5. Your position at the end of the round in two sentences, with confidence, and what the `[ev]` PR should ask Ev: one decision, two, or none (if the core alone is the fix and reads no forbidden extent, is there anything left that needs Ev beyond a report?).
Do not move on a point unless the other's argument is one you cannot answer. Send with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then end your turn.

===== DESIGNER A, ROUND-1 REPORT =====

## For Ev

**Where we stand.** Both designers recommend the same answer. This body is valid. The defect is that the check decides "beside the shared edge" per cell of its walk, so a wedge too shallow to resolve near its edge, but valid, gets the distance test, and whether it passes depends on the pose. The fix is to make that neighbourhood a fact of the pair of faces. **One thing needs your ruling (point 5 below):** that neighbourhood is the in-band stretch your PR 4335 ruling said nothing should read.

**1. The sentence "a reading inside the band refuses as ambiguous, never as Holds or Violated": right as it stands. I withdraw my change (sure).**
- In the kernel's sign rule, "inside the band" means a margin between ε and K·ε. A margin of at most ε is Zero, a positive claim that two things are one; it is not a reading inside the band.
- The distance step answers Crosses only at Zero. A gap inside the band is refused (`Sliver`), as the sentence says.
- What the sentence leaves out is what a Zero angle reading means: the narrower face lies within ε of the other face along its whole run, like PR 7456's 1e-7 m strip at 5e-12 m.
  - Your census clause (PR 4335) already answers this for cells that share an edge: "a Zero is a coincidence (the cells are one over their extent)", the defect of the operation that made the body.
  - I would add only "a Zero is a coincidence, as the census reads one", and only if you want the clause self-contained. This is optional, not a fork.

**2. What was measured: the failure seen on today's main is a pose-dependent refusal, not a false Crosses (sure).**
- The test body: the same sliver with its far end 20ε deep. Its angle reading is 2·K·ε, so the clause says it holds.
- It reads Embedded in 2 of 7 poses. In the other 5 it is refused for running out of subdivision depth.
- That refusal is raised where the distance test splits a pair of cells that are not touching (`clearance.rs`, the split at the end of a non-touching pair). It is not raised by the angle certificate, which would refuse `Uncertified` instead. This supports the per-cell mechanism.
- So the fix must make that body Embedded in every pose, and the unit must pin it across all 7 poses.
- The proposed cheap first step (between faces that meet, inside the neighbourhood, offer no witness and refuse) only turns a false Crosses, seen only on an unmerged head, into a refusal. It leaves the measured defect as it is. I would not land it alone, or call it the fix.

**3. Defining the neighbourhood: one definition for flat faces; for curved ones I take the other designer's (likely).**
- For flat faces both versions give the same distance s, where s·sin θ = K·ε: 0.2 m for this sliver.
- Mine ("band ÷ the pair's least parting rate over the run") fails at a smooth seam. The parting rate there goes to 0, so the neighbourhood swallows the whole face pair. I adopt the other designer's version instead:
  - It takes the angle at the shared edge from tier 3's verdict: the lesser of the wedge and what is left of the turn, with the sine taken as one from a right angle on.
  - So a smooth seam or a square corner keeps today's narrow tube, K·ε wide.
  - At a vertex the two faces share and nothing else, the check takes its own angle there, since tier 3 holds no fact.
- **The cost is right as the other designer states it.** A cell inside the neighbourhood that does not touch the edge needs a proof covering the strip from the edge out to the cell. A positive parting rate over the cell alone proves nothing.
- That strip proof is one decision, the strip's length times its least rate against the band, not a chain of decisions. I know of no other cost.

**4. "Never ask distance between faces that meet" and "a gap of at most ε between meeting faces always refuses": one family, and I hold neither beyond a first step (sure).**
- My own version refuses valid bodies. A face that curls back over its neighbour while staying a centimetre clear has a parting rate that turns negative, so the angle reading alone cannot certify it. Distance is needed out there.
- I withdraw it as an end state.

**5. Provenance of `[topology.census]`'s "That neighbourhood is not a coincidence, and its extent is not a number the census reads": your own engaged ruling (sure).**
- It came in with PR 4335 (merged 2026-10-09), after several rounds where you questioned the lever, asked for the framing "the greatest distance beyond what they share" (which was adopted), and approved the text ("sounds good!").
- The reply you approved also said: "That extent (about Kε / sin α) is a level set, not a decision. Nothing should read it." A matching sentence, "never the extent of a stretch where they lie within the band", was dropped from the validity paragraph only because the census clause already said it.
- **This cuts both ways, and it is the question for you.**
  - It confirms the body is valid: being thin beside the edge is not a coincidence.
  - But both designers' fixes read exactly that extent, K·ε / sin θ, to decide where distance stops being asked.
- My reading (likely): what PR 4335 forbids is deciding validity by that extent. Here it would only mark where one valid proof (the angle) hands over to another (distance), and no finding ever fires on it.
- The alternative that never reads it is point 4's, which refuses valid curling bodies.
- **Ruling asked:** may the check use that extent as the hand-over between the angle reading and the distance reading, provided it is never a finding?

**6. Renaming `Crosses`, and wording `Crosses` and `Sliver` alike: a row for the gate, not this fork (likely).** `[tolerance.recourse]` (i) and (iv) already require one story per decision. I agree with the other designer that they read differently today, in the shell's messages too.

## For the orchestrator

- **What I ran (on main `18fa612a7`):** the scratch probe from round 0, unchanged. I added no new runs. I traced where the 20ε refusal is raised: `EngineRefusal::Budget{stop}` at the split of a non-touching pair (`clearance.rs`, the `walk.split(... split_by(pair, x, y, axes))` arm, around line 2650). The touching block maps a depth stop to `Uncertified` instead (around line 2471). The refusal I measured was `Budget{Depth}`, so it came from the distance path.
- **Provenance:** `git log origin/main -S'neighbourhood is not a coincidence'` (after `git fetch --deepen=1500`) finds `ea68daa237` and `49320fb115` (2026-10-09), both on PR 4335. Ev's comments were read through `gh api repos/evgunter/cad/issues/4335/comments`. The "nothing should read it" sentence is in the orchestrator's 2026-10-09T06:56 comment, and Ev answered "makes sense" and then "sounds good!".
- **Moved by the other report:** points 1, 3 and 4, on arguments I could not answer: the sign rule's meaning of the band, the neighbourhood swallowing a whole face pair at a smooth seam, and the strip proof.
- **Not moved:** point 2. The cheap step does not address the measured defect.
- **Real splits left for Ev:** only point 5's ruling. Everything else converges.
- **Not checked:**
  - That the departure site refuses on Zero and in-band alike (the other designer's reading). I did not trace it.
  - Tier 3's reading of a Zero angle reading (the 1e-7 strip).
  - Any curved shallow wedge on main.
