## For Ev

**The decision that remains.** A fillet's arc is built on its centre, and the centre is a crossing of two offset curves. Where that crossing is nearly tangent, does the arc claim where it stands (and refuse where rounding moves it), or is it admitted as a crossing's root now is, "which root, not how near"?

**Recommendation: a fillet claims its arc, and nothing else.** Confidence: **likely**.
- **Its centre and its joints are places along curves, and claim nothing along them.** You approved that principle for a crossing's root in PR 9181. No band at the rounding reach holds them.
- **Its arc is the body's points, and is held.** Only as the sweep nears a half turn does rounding move the arc, and there the fillet refuses.
- **Fit asks about the arc, not about a place:** how far the arc would move if the fillet ended at the leg's end.

Terms.
- **Offset curve**: a leg's carrier moved by the fillet radius r. On a circular leg of radius R its radius is ρ. The centre P is where the two offset curves cross.
- **Joint**: the stored point where the fillet meets a leg. **Sweep**: the angle the fillet arc turns through, which is the angle between its two joints' normals.
- **Crossing's sine**: the sine of the angle at which the offset curves cross at P. It equals the sine of the sweep, so it is small at a small sweep and near a half turn.
- **Half-turn side / small-sweep side**: the two ways the crossing is nearly tangent.
- **Rounding reach**: `Tolerance::rounding_reach`. Every threshold below is box/reach as that door gives it; the degrees quoted are today's door (1.97e-4 at ε = 1e-9, 0.2 at ε = 1e-12) and move with it.

**Premise check: the three reports' agreement on the half-turn side is worded against text you have since approved.** All three said the band is "decided where the centre is made, as the least turn's pole is". "Float rounding" now says, from PR 9181: "A crossing's root's place along its curve, searched or closed form, is a quotient of this kind, its residual over its crossing's sine, but a re-posing removes it ... so the pole's reach does not apply to it." The fillet's centre is exactly such a place. So a band that rests on the centre being ill-placed is excluded by that sentence. Two reports' margins rest on that and nothing else: they read the crossing's sine with no side in it, so they also refuse the small-sweep side.

### 1. What moved, and whether my round-5 argument is answered

- **Answered by neither other report.** Neither addresses the small-sweep side or contests the measurement. One adds a figure that agrees with mine: at every clearance its built centre stands about 0.1 ε off both offset curves, while on the half-turn side the arc's middle stands 0.33 to 3,500 ε off exact.
- **Answered in its favour by PR 9181's text.** My round-5 test for a place that claims nothing was: no verdict reads it, and its rounding moves no point of the body. The first half is now ratified (DL5.2: a decision about a root against a feature "is asked of the model in a form the crossing's sine does not enter"). The second half is what the ratified text does not say, and it is the decision above.
- **What moved in my own state.**
  - *The half-turn band's ground.* It moves from the centre to the arc. The fact under it is exact, not fitted: the two legs' roundings move the arc's middle by their sum over twice the cosine of half the sweep, and move the centre along the chord by their difference over twice the sine of half the sweep. The first grows only at a half turn. The second grows at a small sweep and moves labels only. (Derived; it matches my round-5 model on both sides. Not measured on the crate as such.)
  - *The joint.* In round 4 I asked for a new sentence in `[placement.frame]`. I now think none is needed: the joint question is the one PR 9181 decided for a crossing's root, and you chose that the stored place claims nothing along the curve. (likely: the joint is a tangent contact, not a crossing, so this is the same principle by analogy.)
  - *Fit's form.* It becomes DL5.2's three arms (section 3). That settles a point I left open: a fit decided "one meeting" emits the fillet tangent at the leg's end, not the crossing's centre with the joint moved.

### 2. The small-sweep side

**What differs between the reports' final states.**

| | The other two reports | This report |
|---|---|---|
| Where the conditioning margin applies | Wherever the crossing's sine is under box/reach, on both sides | Only where the arc's own points move: the half-turn side |
| What fit reads | The distance between two centres, as the unit builds it | How far the arc would move |
| A fillet sweeping less than asin(box/reach) (0.011° at ε = 1e-9, 11.5° at 1e-12) | Refuses, in every frame | Builds, wherever fit decides |

**Do the frame-dependent verdicts stand?**
- *As the unit is built:* yes. Measured at its head, ε = 1e-12, six frames: the same body builds in some frames and refuses in others at runs of 100 to 1,000 ε.
- *Under the other reports' state:* no, because the whole class refuses. But the refusal's lever is not true there. The loops refused are right: in an exact model the loop's points agree between frames to 0.03 ε while the centre and joints differ by 28,000 ε.
- *Under this report's state:* no, in the model. Fit's reading agrees between all six frames to 0.06 ε. It is not built.

**The choice, on those differences.** Build the small-sweep side and re-pose fit. Three grounds:
- The ratified sentence says the reach does not apply where a re-posing removes the lever, and one does.
- The brief asks for a refusal "with a true lever". "The legs do not place this fillet" is false of a fillet placed to 0.03 ε.
- The class is ordinary at small ε: with today's door at 1e-12 it is every fillet easing a kink of under 11.5°.

Its cost is one unbuilt reading, and a wider band for fit (section 4). Confidence: **sure** on the principle, **unsure** on details nobody has built.

### 3. The final state, both sides

- **The centre.** Three arms on the offset curves' clearance, where it is made, as the unit has them: decided tangent gives the one centre on the line of the legs' centres; in band escalates; decided apart refuses as disjoint; otherwise the crossing.
- **Half-turn side.** After the crossing arm, one conditioning verdict on the arc: the reach times the crossing's sine, against the box, read only where the two joint normals oppose. Not positive refuses with one typed reason on both doors (arc × arc, line × arc): the fillet turns so nearly half a turn that its legs do not place it. The lever is the radius. Inside the conditioned region the arc is within the headroom of exact in any frame.
- **Small-sweep side.** Nothing refuses for the centre or the joints. Their places differ between frames; the loop does not.
- **The joints, everywhere.** Points of both curves, stored as computed. No band on ρ at the reach. ρ within its own band still refuses.
- **Fit, everywhere.** One question: how far would the arc move if the fillet ended at the leg's end?
  - Under a quarter turn it is asked with no crossing in it: how far the fillet tangent at the leg's end stands from the other leg.
  - From a quarter turn up it is the distance between the two centres, the unit's margin. The two agree at a quarter turn.
  - Within ε: one meeting. The fillet ends at the leg's end, and is the fillet tangent there.
  - Beyond K·ε: apart. The side is read at the stored joint.
  - Between: refuses as unresolved at the band, the zone PR 9181 already accepts for a root against an end.

### 4. The corrected sentence for the class

As the unit is built, the round-5 sentence stands:
> A nested fillet whose run past a joint is shorter than K·ε·R/ρ no longer builds. Below ε·R/ρ the fillet ends at the leg's end, and the run it drops lies within ε of the fillet's own circle (worst measured 0.041 ε). Between the two it refuses and drops nothing: the run is there, and near ρ's band it stands up to K²ε²R/(2rρ) off the circle (3.78 ε at ρ = 1.2·K·ε).

Under the final state above (s is the sine of the sweep, or 1 from a quarter turn up):
> A nested fillet whose run past a joint is shorter than K·ε·R/(ρ·s) no longer keeps that run. Below ε·R/(ρ·s) the fillet ends at the leg's end, and the arc it emits is within ε of the asked one. Between the two it refuses and drops nothing. Main kept every run longer than K·ε. Two more classes refuse: a fillet whose sweep is within asin(box/reach) of a half turn and whose offset curves are not decided tangent, and a fillet whose ρ is within its band.

The factor 1/s is 1.4 at a 45° fillet and ten at 6°. "Within ε of the asked one" is reasoned, not measured.

### 5. The decision as I would put it to you

Where the sentence goes: `crates/geom-core/README.md`, "Float rounding", after "so the pole's reach does not apply to it."

- **Claimed (recommended):** "A curve built on such a place is not a decision from it. Where the place's lever moves the curve's own points (today: a fillet's arc as its sweep nears a half turn), no re-posing removes it, and the band reaches as the pole's does."
- **Admitted:** "A curve built on such a place is admitted as the root is: it says which curve, not how near (today: a fillet near a half turn is a circle of the asked radius tangent to both legs within the band, and may stand further than the band from the model's fillet)."

| | Claimed (recommended) | Admitted |
|---|---|---|
| Makes true | Every emitted fillet arc is within the headroom of the exact fillet of its legs, in any frame. | Every fillet whose offset curves cross builds. The fillet's door has one fewer refusal. |
| Costs | A fillet within asin(box/reach) of a half turn refuses: 0.011° at ε = 1e-9, 11.5° at 1e-12. By one report's figure that is an offset clearance under 9.7e-9·ρ at 1e-9 and 0.01·ρ at 1e-12. The exact-fit radius still builds, through the decided-tangent arm. | The same sketch gives arcs whose middles differ between frames: 13 to 32,000 ε at ε = 1e-12 (the review), 240 and 800 ε between two frames' exact answers (mine), 2.2 ε at 1e-9 (the review). `[placement.frame]`'s "the body up to that rigid map ... the same in any frame" is then false for these fillets. |
| Reversible | Yes: delete the verdict. | Yes: add it. |

Why I recommend claimed: `[simple.conditioned]` asks that a computation be well-conditioned "where its result is decided", and the arc is a result. PR 9181's root differs in kind: wherever along its curve the stored root sits, the body's points are the same within the band. Here they are not.

**Does the new text change my answer?**
- *PR 9181's crossing sentence and DL5.2:* yes, as above. They decide the small-sweep side and the joint, give fit its form, and make the half-turn band a question for you.
- *PR 8299's sentence* ("A rounding bound is not a value a site holds"): no. It confirms the form: the half-turn verdict compares a geometric lever with the reach read through the door, and holds no count of its own. It rules out any state that estimates the centre's error at the site and compares that to ε.
- *PR 9022's bullet* ("a count of spacings standing for a computation's error is an estimate, which no site holds"): no. The centre is a closed form and nothing iterates. It is the rule that removes the fitted gate this fork began with.
- *The proposed restatement of the floor:* no. It moves the degrees above, not the state.

**Ratified text to change.** "Float rounding": the one sentence chosen above. DL5.2's list of sine-free questions gains fit's, which lands with the code as a current means. `crates/profile/README.md`: the refusal envelope gains the half-turn refusal, fit's margin is restated, and "Enclosing tangency" takes the corrected sentence. DESIGN.md: nothing; I withdraw the `[placement.frame]` sentence I proposed in round 4.

## For the orchestrator

**Nothing was built or run this round.** I read `origin/main` at `71ff35a37cf5` (`crates/geom-core/README.md`, "Float rounding" and DL5.2) and PR 9181's thread. Every crate figure quoted is round 5's (unit head `6492acfea621`, main `991ad00ba9`) or the review's; every model figure is round 5's `crossing.py`.

**Provenance of the sentence everything turns on.** The crossing sentence and DL5.2's present wording came in commit `cbbaa53f8c3`, merged by PR 9181 ("[ev] A crossing's root at f64 says which root, not how near; readers ask the curve against the feature"). Ev's approval is in its thread: "ok, i think this is good". The thread's first form of the question had each sign "posed within the rounding reach ... on its lever over its sine"; Ev's answer was the other one. That is the same fork as a band on a place along a curve.

**Consequences for the `[ev]` PR text.**
- The half-turn band must be stated on the arc, not on the centre's place. "As the least turn's pole is, where the centre is made" reads against the README as it now stands.
- The joint question from round 4 should be stated as following PR 9181, with its citation, not asked again. If the other two reports still recommend a band on ρ at the reach, that is the question PR 9181 answered, and they should say what distinguishes a tangent joint from a root.
- The question that remains is section 5's, and it is one sentence in "Float rounding".
- The reach's figures should be written as box/reach from the door. The floor's restatement is not on main; I quoted today's values only.

**Not established.**
- The re-posed fit is unbuilt. Open: which side of the line of centres the fillet tangent at the leg's end lies on; the reading on a straight leg; the same reading at `Interval`, where the joint's enclosure widens by the crossing's sine and a fit that reads it would be undecided throughout (DL5.2 wants the reading the same at every scalar).
- A second-order term in fit under a quarter turn. The fillet tangent at the leg's end also stands off the dropped run by about the square of the centres' distance over 2r. It can pass the first-order reading only where the sine of the sweep is under √(K·ε/(2r)), and there the fillet arc's own sagitta is under ε, which I expect the flatness read to refuse. Reasoned, not run.
- The factor of two in the half-turn margin. The arc's exact lever is one over the cosine of half the sweep, which near a half turn is two over the crossing's sine. The three reports' thresholds use the sine. The build should settle it in one place, against `least_turn`'s own `2·arm`. A margin on the cosine of half the sweep needs no side test, since it does not vanish at a small sweep.
- The arm in that margin (box, or a read of the corner's own extent), as in round 5.
- Whether line × line fillets carry either lever through `Line2::meet`. Unread.
- The reach verdict (which side of the line through a leg's centre and the corner P lies) on the small-sweep side, where the corner slides with the centre. Unread this round.
- "Within ε of the asked one" for a fit decided one meeting under the wider band: reasoned from the reading's definition, not measured. The 0.041 ε figure belongs to the unit's narrower window.

**Corrections to my own earlier reports.**
- Round 4's proposed `[placement.frame]` sentence is withdrawn; PR 9181 carries the principle.
- Round 5 put the half-turn band on the crossing (`reach·sin θ − box` "where the centre is made"). The verdict and its threshold stand; its ground is the arc.

**Scratch on disk, safe to delete:** `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/` (rounds 1 to 5: scripts, `probe-round2.patch`, `r4/`, `r5/`). No worktree or target directory exists; `/home/user/cad` is untouched; nothing is in the shared scratchpad. This report is also at `/root/.local/share/cad-work/designer-fillet-r6-C/round-6.md`.
