## For Ev

**Short answers.**
1. Yes, most of it can go, and I no longer hold the state I agreed to. Part of the problem is how the distance is computed, and that part can be re-posed away. The rest is not a rounding problem, so no arithmetic fixes it. The steep/shallow split guards a promise the tolerance cannot keep even in exact arithmetic. The cases are not natural at the real threshold; the interim stand-in makes them look natural.
2. Your confusion is warranted. The two wordings let the door conclude nearly the same thing; the difference is a gate, not a different claim. Example below.
3. Yes, decision 3 exists only inside decision 1. Nothing forces `Interval` in an `f64` run. If the split goes, the question never arises.

**Terms.** ε: within ε is the same point; beyond Kε is apart (K = 10). *Sine*: the angle at which the curve crosses the surface. *Root*: the parameter where the curve is exactly on the surface. *In-band run*: the stretch of the curve that is within ε of the surface, ε ÷ sine each side of the root. *L*: the size of the numbers the distance to the surface is computed from. *u*: `f64` rounding, 1.1e-16.

**1. Where the ill-conditioning comes from.**
- **From how the distance is formed (removable).** Today the curve point is evaluated in world coordinates and the surface's origin is subtracted. So L includes the part's distance from the world origin, and for a sphere or cylinder a squared form over 2r. Forming the distance in the surface's own frame makes L the part's size. This is a plain re-posing, already owed by "Float rounding", and it is worth doing under every answer. It removes the cases where a part 100 m from the origin looks shallow at 12°.
- **From the geometry (not removable, and not rounding).** A root's place along the curve is (offset from the surface) ÷ sine. Move the surface by ε, which by definition changes nothing, and the root moves ε ÷ sine. At sine 1e-3 that is 1000ε. Rounding moves it by about u·L ÷ sine, which the admission rule keeps well under ε ÷ sine. In the worst measured case that is 56ε, against an in-band run of 1000ε.
- **What the split was guarding.** "The stored root is within the band, along the curve, of the exact root." Exact arithmetic on a model ε away breaks that promise 18 times worse than `f64` does. PR 8145 already accepts this: its example, a root 500ε inside a trim edge at slope 1e-3, reads "inside" although the curve is half an ε from that edge.
- **What the `f64` root actually is.** It is a point of the curve whose distance from the surface is about u·L, far inside ε. So it is the exact root of a surface moved by a fraction of ε. That is what `[simple.conditioned]` means by treating `f64` values as real numbers. The measured fact added to this PR concedes it for steep crossings ("it does not claim exact containment"). The split only draws a line through a claim that is the same on both sides.

**The simplest final state I can defend (likely).**
- **The root:** PR 9147's first form. One bracket, adjacent floats, read as real numbers. No pose, no second bracket, no `Interval`.
- **The distance:** formed in the surface's frame.
- **What a stored root claims:** it is on the curve, it reads on the surface within the band, and it lies in the piece the search showed holds exactly one crossing. It does not claim to be within the band of the exact root along the curve.
- **The reader that needs more.** "Is the crossing on this trim edge?" asked of the root's place inherits the ÷ sine. Asked as "does the curve come within the band of the edge?" it does not: that is a distance between two curves, with no sine in it. If the curve meets no edge within the band, the stored point and the exact root are on the same side of every edge, because the curve between them never leaves the band of the surface and would have had to pass an edge. So inside-or-outside is then safe to read at the stored point.
- This is one re-posed question in one place. It covers closed-form crossings too, which have the same exposure today. The alternative is a conditional in every door that places a root (the ring composite, the foot of PR 9203, the conics of PR 9001, each closed form).
- **What it leaves possible until that reader is built:** a shallow crossing whose in-band run passes a trim edge is read at the stored point alone, with or without rounding. That is main's behaviour for closed forms today.
- **Reversible:** yes. The pose can be added in front of the bracket later with nothing else changing.

**If you want the stronger promise** (a definite `f64` answer about the root's place always matches the exact model's), then a split is forced, because ÷ sine is intrinsic. The least machinery is then the pose plus the band bracket. `Interval` is still not forced; it only narrows that bracket.

**Are the cases natural?** "Shallow" means sine below L ÷ R, where R is about 5,000 km at the default ε (1e-9) and 5 km at ε 1e-12.

| Case | Sine that counts as shallow | How common |
|---|---|---|
| 1 m part at the origin, default ε, true R | below about 5e-7 (0.00003°) | only designed tangency, which is read as a touch anyway |
| 1 km part, default ε, true R | below about 4e-4 (0.02°) | rare |
| 1 m part, ε 1e-12, true R | below about 5e-4 (0.03°) | rare; that ε is a test setting |
| 1 km part, ε 1e-12, true R | below about 0.4 (24°) | common, but it asks picometres on a kilometre |
| 1 m part at the origin, interim box stand-in | below about 2.5e-3 (0.15°) | uncommon |
| part 100 m from the origin, interim box stand-in | below about 0.2 (12°) | common; an artefact of the stand-in and of world-frame L |

What a user sees on a shallow crossing:
- **PR 9147's first form:** an answer. It differs from the exact model's only when a trim edge, span end or other root lies within u·L ÷ sine of the root. In that situation the curve is within a fraction of ε of that feature, so the answer given ("on the edge") is true of the curve to within tolerance.
- **Pose plus band bracket:** an answer, unless such a feature lies within 2Kε ÷ sine; then a refusal.
- **Pose plus refusal:** a refusal.

**2. Decision 2 against the rejected wording, on one example.** Two adjacent floats t₁ < t₂; the distance reads positive at t₁ and negative at t₂. The exact root is 56ε further along (1 km cylinder, sine 1e-3, ε 1e-12).
- **Rejected wording** ("any `f64` sign change is the enclosure"): the door concludes the root is between t₁ and t₂. Literally false here.
- **Decision 2's wording:** the door may conclude that only if the crossing first passed the steepness test. This one fails it, so the door goes to the wide bracket.
- **On a crossing that passes:** the door concludes the same thing as the rejected wording, and it is still not literally true (the measured fact: it can miss by rounding). So the only difference is which crossings are let through. Neither wording says what the bracket really establishes.

**5. The sentences, restated as principle.** I withdraw the ones I proposed. They stated a mechanism (a bracket's form, "past the band") as a rule.
- **For "Float rounding":** "A root computed at `f64` is the exact root of a model within the run's rounding headroom of the stored one, like every `f64` value. How far it lies along its curve from the stored model's own root grows as the crossing flattens, and so does the stretch over which the curve is on the surface at all. Nothing at `f64` bounds either. A question that needs the place along the curve more finely than that is asked another way, so that no flat crossing enters it, or is run at `Interval`."
- **For DL5.2**, in place of "within the enclosure of the model's root its search proved": "it lies where its search showed exactly one root lies, and the equation it solves reads zero there. At `Interval` that is an enclosure of every member's root. At `f64` it says which root, not how near."
- **Current means, not rules:** adjacent floats; bisection on the distance; any threshold constant; the surface-frame form of the distance.
- **A detail I cannot remove:** "which root" needs some statement that the piece holds one crossing. That is the search's monotone check today.

**Ratified text this touches.**
- DESIGN `[verdicts]` says a formula whose error is amplified by a division by a sine "is a defect, re-posed, never covered by K". I read that as supporting this answer: the amplified thing is the reader's question, and the re-posing is asking it of the curve and the edge. It does not call for a bracket around the amplified value.
- The standard "a root more than Kε along the curve from the exact one is wrong" comes from an agent-filed P0 (PR 4357). I found no place where you set it. I would ask you directly whether you hold it, because the conic machinery of PR 9001 rests on the same standard.

**Confidence.**
- The split is not forced by rounding: likely.
- The surface-frame re-posing is right under every answer: sure.
- "No edge within the band means the same side at the stored point and the exact root": likely (argued, not built).
- The naturalness figures: likely (computed from R and L, nothing run).
- That this should replace the three-round state: likely, held less firmly than the rest. I agreed to that state for three rounds and am now reversing.

## For the orchestrator

**I reverse my rounds 1 to 3.** All three of us took "stored root within the band, along the carrier, of the exact root" as the requirement and designed machinery to meet it. Per `designer.md` §1 that was the layer above asking the wrong question. The round-3 state stays coherent as the fallback if Ev wants the stronger promise.

**What I could not check, and what would decide it.**
1. **The same-side argument.** It needs a careful statement at the band's gap: an edge between ε and Kε from the curve escalates as usual. It also needs to be checked for a span end and for a second root, not only a trim edge. Have someone try to break it on paper before anything is built.
2. **Does the trim reader already have the curve-against-edge reading?** SPLICE's stretch reading (PR 8039) and the boundary pass (`work/splice/a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door.md`) look like that mechanism. I read only the titles. If it exists, the reader re-posing is routing, not new machinery. PR 8145's body named this as "SPLICE's stretch-reading question" and its Answer 2 was this re-posing for searched crossings alone. Under my answer the root stays the root (Answer 1 stands) and the edge question is added as its own reading, for closed forms as well.
3. **Lane agreement.** In the 56ε case the `f64` stored number lies outside the `Interval` lane's bracket. Check what happens where an `Interval` leaf reads an `f64` witness's parameter (PR 8145's "leaf against witness"): a loud `OutsideBracket` is acceptable, and a silent different answer needs a row. Measure on the 1 km cylinder at ε 1e-12.
4. **Build the 56ε body on PR 9147's first form** and look at what the finished body is, not only at the distance. My claim is that "on the edge" there is a valid reading: the curve is 0.056ε from the edge.
5. **Provenance.** `git log -S'amplified by a vanishing' -- docs/DESIGN.md` finds `[ev]`-titled commits, so the `[verdicts]` sentence was at least put to Ev. I did not trace Ev's own words on it. I did not search for an Ev statement of the along-the-carrier standard beyond PR 4357's row.

**Consequences if Ev takes it.**
- PR 9147 returns to its first form at the root. The pose and the band bracket come out, and the box stand-in and the `Tol` threading are not needed for it. The P3 row's conclusion turns out nearer right than we said, but its wording should be the DL5.2 principle above, not "the real-number reading's enclosure".
- The surface-frame distance is a unit of its own. `walk::closed` and `certify.rs`'s re-read must move together so both read one residual.
- PR 9203 (the foot) and PR 9001 (conics) rest on the same standard. If Ev drops it, PR 9001's root step, its double-double sentence and the conic root-slack charge all lose their reason. Tell ONEROUND before Ev answers 9001. The answer may not transfer whole: the conic walk's count of roots and its Villarceau cases are a separate matter from root placement.
- PR 9181's body says the designers "agree on the final state". That is no longer true of this report.

**If Ev keeps the stronger promise:** my round-3 report stands as written. The surface-frame re-posing should still land first, since it shrinks the shallow class under both the box and R.

**Not read.** PRs 9203, 9022, 8315, 9005 and 8299 beyond what the briefs quote; `work/scalar/log.md` "F1"; the review that measured the 1000 km cylinder.
