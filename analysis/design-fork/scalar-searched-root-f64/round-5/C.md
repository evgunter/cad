## For Ev

**Recommendation (likely).** Keep one test. Nothing past it refuses, and nothing reads `Interval`.
- The distance is formed in the surface's own frame, so where a part sits in the world drops out.
- A crossing steep enough for the run's rounding (lever, meaning size of its numbers ÷ sine, within the rounding reach) stores its root as two adjacent floats, read as real numbers.
- A crossing past that is held in the stretch where the curve is not apart from the surface, with its one crossing inside. Readers read the stretch as its reach. No answer is wrong; a boundary inside the stretch refuses. After the re-pose that happens only for near-tangent crossings on kilometre-scale surfaces or at picometre tolerances.
- This replaces the refusal I leaned to last round. The band does decide "one crossing in this stretch", and a refusal would throw that decided answer away.
- The texts state only this principle. The stretch's form, the constants and the box are means, described in the code's docs.

**One question for you:** at `f64`, does a stored root still claim to stand where the stored model's own root stands, to within the band's spare room, as DL5.2 has said since PR 8145?
- **Yes:** the state above.
- **No:** no test. A stored root says which root, not how near, and DL5.2 changes to say so. A reader that needs a side of a trim edge asks instead whether the curve comes within the band of that edge, and that reader is owed before shallow answers are safe.

## For the orchestrator

**1a. A's case: sine 1e-3, L 0.1 m, ε 1e-9, a trim edge 20 bands from the root.**
- **Do all admissible models agree on the edge's side?** No. Surfaces moved by up to ε put the root anywhere within ±1,000 bands, so they split on which side the edge falls. Rounding moves the root by only about 5e-6 of a band here (0.5·u·0.1 ÷ 1e-3, over ε).
- **What my design answers:** the stored model's side, read at two adjacent floats ("inside", say). That is the outcome PR 8145 put to Ev. Its body (Answer 1) says a root 500 bands inside a trim edge at slope 1e-3 "reads `In`, as a straight edge does", although the curve passes half an ε from that edge.
- **Why the door's test, not the reader, carries this:** the protected claim is made at the door. DL5.2 says "this number lies within that enclosure of the true root".
  - A reader sees only the stored number. It cannot tell a root stored 56 bands off from one stored 5e-6 of a band off.
  - The disagreement A points to is a different fact: the curve passes within the band of the edge. PR 8145 scoped that out as "SPLICE's stretch-reading question", the same for closed forms.
  - A reader for it is worth having under every answer, beside the root's side, not in place of it.

**1b. Provenance (shallow checkout; `git log --all -S` plus `gh api`).** No clause says "within the headroom of the stored model's exact root" in those words. It is two ratified clauses read together:
- **DL5.2's exact-root standard: PR 8145** (`3606d1cebb7`, "[ev] DL5.2: a searched crossing's check encloses the root", merged `933119f5e7`).
  - It asked this very question.
  - Ev: "otherwise looks good (aside from my preexisting unease about raising f64 values to T)". Ev's one inline note was about "last resort", not this.
  - The text: "A root, a foot or a crossing with no closed form is one number proposed for a value the model does determine, its root: what the search chooses is which number stands for the root, not where the root is."
  - And: "this number lies within that enclosure of the true root and its residual reads zero".
- **The relaxation to the headroom at `f64`:**
  - `[simple.conditioned]`, PR 6329 (`31576a6c6ee`): once posed, `f64` values are real numbers.
  - "Float rounding", PR 6964 (`f8cc36edf54`; Ev: "ok this sounds good!"): R is "the longest lever over which a short chain's rounding still fits the headroom".
- **`[verdicts]`** ("a formula whose error is amplified by a vanishing quantity (a division by sin θ …) is a defect, re-posed, never covered by K"). `-S` reaches only `a0408d82ef3` (the near-tangent census fork's recommendation half) and a merge. I found no Ev ruling on it.
- **So A is half right.** Ev never wrote "headroom along the curve". But Ev did rule the exact-root enclosure as the answer to an `[ev]` question, and the headroom is only that standard's `f64` slack. The standard was not first set by the agent-filed P0 (PR 4357).

**1c. "Admissible candidate" means parameters the check admits.** DL5.2:
- "Another candidate the same check would admit could have been drawn, so a reader … gives the answer every admissible candidate gives".
- The door returns "how far another admissible candidate could lie from it".
- "Member" is DL5.2's word for an enclosure scalar's family ("a reader answers for every member or refuses"), never for surfaces moved by ε. At `f64` there is one model: the stored numbers.

**2. Addressed to A; two notes for whoever weighs it.**
- 8145's ruling is quoted in 1b.
- **Span end:** the walk already reads "a span end within the band" by its own sign proof (`walk.rs`, `near_end`). A's same-side argument there coincides with an existing reading.
- **Second root:** the same-side argument needs the stored point and the true root inside one monotone piece. On PR 9147's head that monotone verdict has its own pose: `slope_lever`, "read only where sixteen units of it stay under the slope's least coefficient", and a window past it.
- **So A's "which root" claim still needs a test.** "No pose" removes only the root's place test, not the machinery class.

**3. What each option saves, and what it costs.** "Rare rows" are those in the agreed table: a 1 km wall at the default ε below sine 2e-4, and a 1 m part at ε 1e-12 below sine 2e-4.

- **C (refuse past R), the baseline.**
  - Text Ev ratifies: the least-turn sentence restated as a principle, and one DL5.2 clause.
  - Machinery: the pose (L, a lower bound on the sine, R through `Tol`), and a window past R.
  - On the composite path that window is the walk's existing kind: a `CrossRefusal` window, "exact outside its windows, and it says nothing inside them" (`cross.rs`).
- **B (the stretch), compared with C.**
  - Saves: a crossing past R with no boundary within 2Kε/s answers rather than refusing. In the final state that is only the rare rows (stretch 0.1 mm for the wall, 0.1 µm for the 1 m part); in the interim under the box, many more.
  - It also keeps a decided fact that C's window discards: exactly one crossing in the stretch.
  - Text: one more clause ("held in the stretch the band decides; that stretch is its reach").
  - Machinery: the stretch search and its slope check (`spline_composite_bracket_band`, built on 9147). The door's composite arm already re-reads the ends.
- **A (no test), compared with both.**
  - Saves: answers where a boundary lies inside the stretch, a sliver of at most 2Kε/s in those same rare rows. It also removes R's threading from the root step; ONEROUND still threads R for the other doors.
  - Text: DL5.2's place claim is withdrawn at `f64`, which changes Ev's 8145 ruling, plus a new "Float rounding" sentence.
  - Machinery: the root's pose and the stretch go. A curve-against-edge reader is added at every side decision (trim, span end, second root), and the slope's pose stays.
  - Until that reader exists, A's interim answers B's and C's 1 km example on the wrong side by 8145's standard (56 bands).
  - The reader also changes 8145's own outcome: the root 500 bands inside now meets the edge within the band, and stops reading `In`.

**4. Position.** I join B's state: pose, then adjacent floats within R, the stretch past R, no `Interval`, the residual in the surface's frame. The split with A is the one question in For Ev.
- **Why I left refusal:** my round-4 precedent (`past_rounding_reach`) is the least turn's pole band, where nothing is left decided. A shallow crossing's band still decides one crossing in a stretch. My own round-4 alternative clause ("only what the band still tells apart is decided") is the principle, and it gives B. A refusal there does not earn its place (designer.md §4).
- **Principle text I would now put** (round 4's sentences, alternative clause taken):
  - "Float rounding", replacing the least-turn sentence: "Where what is decided stays singular however it is posed (a least turn near its pole, a searched root at a shallow crossing), it is read as a real number only while its lever, the size of the numbers it is formed from over what vanishes at its singularity, is within the run's rounding reach. Past that, only what the band still tells apart is decided (for a root, the stretch where its curve is not apart from its surface, holding its one crossing), and anything else refuses."
  - DL5.2: "At `f64` that enclosure is read as real numbers only where the run's rounding cannot move the root past the band's headroom."
- **One correction to B's evidence:** `pose.rs` `Touch { arc, reach }` is the curve-pair touch. In the composite walk, a reading the walk needs that falls in the band is a refusal held as a window (`walk.rs` `Reading::refused`: `Unsettled::Tangency` or `CompositeRefusal::Escalated`). So on this path, "held like a touch" means held like main's composite `Held::Stretch`, not like a composite touch.

**Unchecked.**
- Whether SPLICE's stretch reading (PR 8039; `work/splice/a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door.md`) already gives the in-band edge-passage reading. If it does, A's reader is routing rather than new machinery, and it is worth having under every answer.
- PRs 9203 (the foot) and 9001 (conics) rest on the same standard. If Ev answers "no", tell ONEROUND before 9001 is answered.
