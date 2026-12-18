## For Ev

**I sign the draft's state and its one question. I amend its wording in four places, each for a reason below.** The state is the split all three reports hold: a fillet refuses near a half turn, builds at a small sweep, and its fit reads how far its arc would move. Confidence in the state: **likely**, unchanged from round 6.

Terms, as in round 6: the **joint** is the stored point where the fillet meets a leg; the **centre** is where the two offset curves cross; the **sweep** is the angle the arc turns through; ρ is a circular leg's offset radius; the **rounding reach** is `Tolerance::rounding_reach`, read as a door.

### D1, the sentence for "Float rounding": amended

As drafted, its two sentences give opposite answers for the one case they were written for. Near a half turn the fillet's centre lies along two offset curves that agree within ε, so the first sentence says it "claims nothing along them", and the second says it "is claimed".

My text:

> A tangent joint is a place of the same kind as a crossing's root: it lies along two of the body's curves where they agree within ε, it claims nothing along them, and what is decided from it is asked with none of its lever in it (today: a fillet's fit asks how far its arc would move if the fillet ended at the leg's end). What is built from a place is not decided from it: where the place's lever moves the body's own points (today: a fillet's centre, which carries its arc, as the sweep nears a half turn), no re-posing removes it, and the pose's band reaches to the rounding reach as the least turn's pole's does.

The three changes, each with its reason:
- **"Curves" becomes "the body's curves".** The joint and the root lie on curves of the body. The centre lies on offset curves, which are not in the body. That one word keeps the first sentence off the half-turn centre and removes the contradiction.
- **"Reads how far points of the body would move" becomes "is asked with none of its lever in it", with fit as today's means.** The sentence just before, which you approved on PR 9181, already gives the rule for a root: "asked with none of that crossing's sine in it". The draft put a second wording of that rule beside it. DL5.2's own three questions (the curve within the band of a trim edge, an end's point within the band of a surface, the curve between two roots within the band) are not "how far points would move", so the draft would have changed what was approved four days ago.
- **"A place whose rounding moves points of the body is claimed" becomes "where the place's lever moves the body's own points".** Every place's rounding moves points by a few unit roundoffs. What is meant is the lever.

### D2, the question: amended in two lines

- **State what "yes" costs, beside what "no" costs.** Yes: a fillet within about asin(box/reach) of a half turn refuses, where main built some of them.
- **Say the first sentence stands either way.** "No" replaces only the second sentence with "admitted". As drafted, "no" could be read as rejecting the joint's sentence too, and nobody recommends that.

### D3, the class: (1) and (2) amended, (3) and "newly built" signed

- **(1) Drop the word "nested".** The run-length formula already carries min(R, |ρ|), which only matters if the class is wider than nested legs, and it is: any fillet under a quarter turn has its window widened by 1/s. I would also add "(main kept every run longer than K·ε)" after "drops nothing", so the reader can see what changed. (likely: the spelling off a nested leg is the unit's min(R, |ρ|), which I have not re-derived.)
- **(2) Give the angle as a range until the build settles a factor of two.** "Within asin(box/reach) to twice that of a half turn: today 0.011° to 0.023° at ε = 1e-9 and 11.5° to 23° at 1e-12." Reason under point 3. This sentence replaces one that told you a class wrongly; it should not state a class half as wide as the one built.

### The three points

**1. The joint: D1's first sentence replaces the `[placement.frame]` sentence on PR 9013.** Confidence: **likely**.
- **PR 9181 is the precedent.** It lets a vertex at a crossing differ between frames by more than the band along its curve, and it changed only the geom-core README; it did not touch DESIGN.md. `[placement.frame]`'s "the body ... the same in any frame" is already read, for a crossing's vertex, as the body's points and not where a cell ends.
- **Kept as written, PR 9013's sentence would now say something false by omission.** It carves out only "a vertex where two of the body's curves meet tangentially". Beside DL5.2 that implies a crossing's vertex is held to ε in any frame, which DL5.2 denies.
- **What it would decide that D1 does not:** only how the DESIGN clause itself reads for a vertex. If you want that said in DESIGN.md, it should be said once for every vertex, root and joint alike: "A vertex is the same in any frame to ε across the curves it lies on, and along them to the stretch over which they agree within ε." I would not add it: PR 9181 did without.
- **On the note that the joint is a tangent contact, not a crossing:** that is why D1 must name the joint, and it does. The principle carries: the joint's rounding keeps it within the stretch where leg and fillet agree within ε (measured in round 2: the loop agrees between frames to 1.6e-15 while the joint moves 12 ε).

**2. The 3.78 ε clause: leave it out of D3, but the claim that the pointwise fit removes the case is not right.** Confidence: **likely**.
- **The two quantities differ.** The pointwise fit bounds how far the *arc* moves, between ε and K·ε in the refused window. The review's 3.78 ε is how far the leg's *run* stands off the fillet's circle. That is the run squared times ρ over 2rR, and nothing in the fit bounds it by construction.
- **From a quarter turn up the case is unchanged.** There the pointwise reading is the distance between the two centres, which is the unit's margin, so the window and the 3.78 ε are the same as today. Under a quarter turn the window is wider by 1/s and the stand-off larger by 1/s².
- **Why it can still leave the sentence.** D3 (1) now says "it refuses and drops nothing", which is the correction the review asked for. The figure is evidence that refusing is right, since the run is real and not within ε of the circle. It belongs in the PR body's measurements, not in the class.
- **I do not know the sweep of the review's fillet.** If it turns a quarter turn or more, a test that expects the case to vanish would fail.

**3. The factor and the form are the builder's, and they change no word of D1. They do change D3 (2)'s numbers.** Confidence: **sure** on the lever, **unsure** which factor the build should take.
- **The exact lever.** The two legs' roundings move the arc's middle by their sum over twice the cosine of half the sweep. Near a half turn that is each rounding over the crossing's sine, and both together at twice that.
- **So the refused angle is asin(box/reach) or twice it**, depending on whether the door's floor stands for one leg's rounding or both. `least_turn` settles the same kind of factor in its own `2·arm`. One place should settle this one, against that.
- **The form.** A margin on the cosine of half the sweep needs no side test, because it does not vanish at a small sweep. A margin on the sine needs the read "the joint normals oppose", which is decided far from zero and is harmless. Either meets D1.

## For the orchestrator

- **Nothing was run.** Read this round: the draft and both round-6 reports; `origin/main` at `297ebbdde223` (the crossing sentence is still in "Float rounding"); PR 9181's file list (`crates/geom-core/README.md` and `docs/DESIGN-FORK-LOG.md` only); PR 9013's DESIGN.md patch and its two comments. `/home/user/cad` is untouched.
- **PR 9013.** It is open, edits `docs/DESIGN.md` `[placement.frame]`, and Ev asked there on 2026-12-13 whether to keep holding an answer. If D1 replaces its sentence, the PR is updated in place: the DESIGN.md hunk goes, the README sentence comes in, and the question at the top becomes D2.
- **Where I differ from the other two round-6 reports.** Both keep the `[placement.frame]` sentence "before Ev". Neither says what it decides beside D1, and neither notes that PR 9181 left DESIGN.md alone. One writes that the pointwise fit "removes the 3.78 ε case" and asks an implementer to pin a row showing it vanish; point 2 says why that row is not safe to pin.
- **Not established, carried from round 6.** The pointwise fit is unbuilt (side of the line of centres, the straight-leg spelling, the reading at `Interval`). The second-order term in fit under a quarter turn is the same quantity as point 2's stand-off; where it could exceed the first-order reading, the fillet arc's own sagitta is under ε, which I expect the flatness read to refuse (reasoned, not run). Whether line × line carries either lever through `Line2::meet` is unread. The figures in D3 are today's door and move with the floor's restatement.
- **Scratch.** This reply is at `/root/.local/share/cad-work/designer-fillet-r7-C/round-7.md`. Earlier rounds' scratch at `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/` is safe to delete. No worktree or target directory of mine exists.
