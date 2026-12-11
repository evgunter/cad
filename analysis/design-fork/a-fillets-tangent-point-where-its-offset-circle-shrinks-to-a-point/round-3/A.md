## For Ev

**The split is a ruling only you can make: when a fillet's radius nearly matches the arc it rounds, is the tangent joint's place along that arc a promised quantity?** I still lean **no (state 3)**, likely. Measured in a unit scene at ε = 1e-9: the second state's band refuses every |R − r| below 1.97e-4·R, while position 1's one-ulp flips (its fit verdict changing outside the sliver band on one ulp of r) only start above R/|ρ| ≈ 1e6. That band is about 200 times stricter than what holds the joint needs here, and at ε = 1e-12 it refuses every fillet within 20% of the arc's radius. The case for the other answer is real, so both are laid out below.

Terms:
- **ρ** = R − σ·τ·r, a circular leg's offset radius.
- **P** is the fillet centre and **O** the leg's centre.
- The **joint** is the stored tangent point, O pushed out to the carrier along the line from O through P.
- The **slide** is how far the joint moves along the leg per rounding of P. On the crate with a well-placed centre it measured 6 to 17 × u·scale·R/|ρ| (u is the unit roundoff).
- The **contact strip** is where the fillet circle and the leg lie within ε of each other. Its length is about √(8rRε/|ρ|), and it always contains the slide many times over.
- The **rounding reach** is `Tolerance::rounding_reach`: the longest lever whose rounding still fits (K−1)·ε. box/reach is 1.97e-4 at ε = 1e-9 and 0.2 at ε = 1e-12.

**Common ground.** All three reports agree on these, and so do I:
- Place the centre with geom-core's `Circles`.
- Delete the fitted lever law (`LEVER_ULPS`), its tripwire and its refusal.
- Classify ρ once on every circular leg.
- Reject position 1, fit and reach reading the stored joint with nothing holding it. It breaks `[placement.frame]` ("every verdict outside the sliver band [is] the same in any frame"); the one-ulp scan above confirms it.

**Fork 1: the joint's place is promised like any vertex's (state 2).**
- Rule: refuse when `R·box > reach·|ρ|` on any arc leg, read through the one `Tolerance` door, as `least_turn` does. Fit and reach read the stored joint as today.
- Makes true:
- One promise for every vertex, with no new sentence in DESIGN.
- Every downstream reader that keys on the vertex is frame-stable: sweep edges, STEP export, dimensions to the vertex, and a boolean of two separately built copies whose faces coincide.
- Two frames' joints differ by at most (K−1)·ε in a box-sized scene, about 0.02·ε in a unit scene.
- Costs:
- It refuses fillets whose loop is right to ulps: |R − r| < 1.97e-4·R at ε = 1e-9 and < 0.2·R at ε = 1e-12, at every part size, because the reach reads the box rather than the scene.
- Even what it promises is the headroom, not ε: up to 9ε in a box-sized scene.
- Reversible.

**Fork 2: the joint's place is promised only as a point of its contact (state 3, my lean).**
- Rule: fit and reach read the centre (details below). Only |ρ| within the band refuses.
- Makes true:
- Every fillet with |ρ| beyond the band builds.
- Every verdict outside the band is the same in any frame.
- The loop agrees between frames to ulps.
- Costs:
- One new sentence (below).
- The vertex differs between frames by the slide. Measured: 1.2e-8 m at ρ = 1e-7 in a unit scene at ε = 1e-9, which is 12ε. Estimated about 1e-4 m at ε = 1e-12 with ρ just past the band.
- Readers that key on the vertex's place see that difference: a STEP vertex, a dimension measured to it, a sweep's seam edge.
- A boolean of two independently built copies with coincident faces can refuse near such a fillet. Both copies' seams lie in a strip where the fillet face and the leg face are within ε of each other.
- The fit band along a nested leg widens by R/|ρ|: tenfold at r = 0.9·R, still far inside the strip.
- Reversible: the band can be added later.

**The sentence that settles it.** `[intrinsic.absolute]` says "within ε of what it describes", but nothing says what a tangent joint describes. The positions crossed for exactly that reason: each reads the same clauses with a different referent. One of these sentences, placed beside `[intrinsic.epsilon]`, decides it:
- For state 2: "A vertex where two curves meet tangentially describes their exact contact point, held like any computed point to the run's headroom."
- For state 3: "A vertex where two curves meet tangentially describes a point of their contact: it lies on both, and where they agree within ε over a stretch, its place along that stretch is the construction's and no verdict reads it."

`[placement.frame]`'s "the body up to that rigid map" then needs a qualifier under state 3 only. `[intrinsic.no-guess]` decides neither: it is about verdicts, and both states emit the foot of P whenever they build.

**My whole final state (state 3)**
- **Centre:** `Circles::radical` and `half_chord` on arc × arc; on line × arc, `(|ρ|−|h|)(|ρ|+|h|)`. This is P at ulps (measured on the crate: ≤ 5e-15 at every ρ tried).
- **ρ classification, once per circular leg:**
- Negative: the fillet encloses the carrier, refused as today.
- Zero: refused. The fillet circle is the leg's own carrier, which is also what verify's carrier identity (margin about 2|ρ|) would say. Its lever is |ρ|, and a smaller ε decides it in the request's favour.
- Positive: built, computed as if exact.
- **Reach:** the sign of P's side of the line through O and the corner. It equals today's setback sign, because the joint lies on the line from O through P. It flips only at true ties of the centre.
- **Fit:** margin min(R, |ρ|)·Δθ, where Δθ is the angle at O from the joint to the leg's far end.
- It is today's margin when |ρ| ≥ R.
- Zero: the arc lands on the authored anchor (`end_side_at` stops absorbing the anchor into the joint).
- Positive: the stored run is at least Kε·R/|ρ|. The slide is c·u·scale·R/|ρ|, and the admission rule makes c·u·scale far smaller than Kε, so a stored leg piece is never reversed and never below the band.
- **Refusal payloads** report the margin they decided on, not the slid setback.
- **Newly refuses:** only |R − r| within the band of zero. Escalation is up to Kε; for example |R − r| ≤ 1e-8 at ε = 1e-9.
- **Newly differs between frames:** the joint's place, by the slide. Nothing else differs beyond ulps, and no verdict outside the band differs. The one possible exception is below.

**What each reader of the vertex is owed under state 3**
- `fillet_leg_fit`, `fillet_leg_reach`: they read the centre, so they are frame-stable.
- The leg-piece emitters (`emit_fillet_in`, `run_in_end`, `emit_fillet_arc`, `retrim_first`): owed a run that is positive and above the band. They get it.
- `centre_split`: owed an arc through the joint within ulps of the fillet circle. It gets that: the joint is off the fillet circle by slide²·|ρ|/(2rR), below an ulp.
- `seg::joint_tangency`: owed a turn at ulps. The second state's crate run measured ≤ 4e-16.
- `seg::build_seg`'s flattening read: the stored sagitta moves by about θ·slide/4, where θ is the fillet's sweep. It can reach the band only in a hairline lens, where |ρ| is roughly within a decade above the band at ε = 1e-12. That is the one possible verdict difference between frames, estimated and unmeasured.
- `Profile::validate`: run lengths are covered by fit; the loop is unchanged.
- `nearest_joint`: a selection, unaffected except at true ties.
- `sweep`, `step-export`, the editor: owed only "a point of the contact". This is where state 3's promise is visible to a user.

**What moved me and what did not**
- The second report's contact strip is the right statement of my round-1 point. It makes it precise: the slide is a small fraction of what ε can observe.
- The third report's crate measurements confirm position 1's flips and the centre's ulp placement. They do not separate states 2 and 3.
- Its reader list is the real case for state 2. I accept the rows about places: export, dimensions, the seam edge, a boolean of two separately built copies. Under state 3 those readers see the slide.
- I do not accept the claim that the next fillet on the same leg inherits the slide in its leg length. In `resolve_arc_pending_ray_arrival`, the incoming side's anchor is the authored `arc.anchor`, not the previous joint. I did not check every door.
- "A decision about the stored joint is ill conditioned" is answered for fit and reach in state 3 by reading the centre. State 2 answers it by bounding the slide below the band; that also holds, and within its band it is sound.

**Confidence:**
- The two states are as described: likely.
- State 2's price: sure (it follows from the reach's definition and was measured).
- State 3's frame-stable verdicts: likely; the flattening caveat is unsure.
- The lean toward state 3: likely, and it depends on your ruling on the sentence.

## For the orchestrator

- **Nothing run this round.** I relied on the third report's crate probe at 4b3825279ae9, and its patch path is in that report. If one number would settle the remaining caveat, it is the flattening read across two frames for hairline-lens fillets with |ρ| between Kε and about 1e-10 at ε = 1e-12. Nobody has measured it.
- **Partly checked:** C's row "next fillet's `leg.len` inherits the slide" (likely in its report). The arc-pending door anchors its incoming side at the authored `arc.anchor`, which argues against the row, but I read only that door.
- **The four estimates of the reach's harshness agree:** 1.97e-4·R at ε = 1e-9 and 0.2·R at ε = 1e-12. If Ev rules for state 2, how harsh that is becomes a separate question about the reach reading the box rather than the scene, as the third report says.
- **State 3 does not need the absorbed-anchor fix alone:** the incoming side's Zero-fit path must also land on the anchor.
- **The second lever:** offset carriers crossing near tangency put the centre's error at about u·ρ·ρ/half-chord. It is untouched by either state; filing belongs with `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`.
- **Nothing written this round.** I made no worktree and no target directory, and `/home/user/cad` is untouched.
