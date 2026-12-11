## For Ev

**Recommendation (likely): a tangent joint's place along its leg is not something the kernel promises. Fit is re-posed to read the fillet's centre (position 3), and reach already reads the centre's side, so it keeps its sign.** I am leaving my first-round position 1 (no new reading: fit and reach decide about the stored joint). The pose band at the rounding reach (position 2) stays rejected.

Terms used below:
- **ρ** = R − σ·τ·r, a circular leg's signed offset radius. P is the fillet centre and O the leg's centre.
- The **joint** is the stored tangent point: O pushed out along P − O to the carrier.
- The **slide** is how far that joint sits from the exact contact point along the leg, about `u·scale·R/|ρ|`.
- **Re-posed** centre: P placed by geom-core's `Circles` on arc×arc, and by `(|ρ|−|h|)(|ρ|+|h|)` on line×arc.

**What moved me.** My first argument was that fit and reach are sound because they decide about the stored joint, and the stored joint is a valid tangent point to within ε. That is true and it does not answer the rule.
- `[simple.conditioned]` asks that a result be well conditioned *where it is decided*. The stored joint is itself a function of the inputs with condition number R/|ρ|.
- So with position 1, one ulp of input flips build against refuse over a window `u·scale·R/|ρ|` wide at each end of the leg (3e-9 m at ρ = 1e-7 on a unit scene), not just at the ulp boundary every decision has. That is an ill-conditioned decision in all but name.
- It has three visible costs:
- It breaks `[intrinsic.invariance]`: the same body built in two frames can differ in *structure* (whether a straight run exists after the fillet), not just in a vertex's place.
- A guided replay records the fit signs and refuses as `flipped` when a lane disagrees.
- The Interval lane would escalate wherever f64 builds in that window.
- A well-conditioned way to pose fit exists (below). Its Zero arm is safe in shape terms: snapping a joint by `s ≤ ε·R/|ρ|` costs `s²|ρ|/(2rR) ≤ ε²R/(2r|ρ|) ≤ ε/(2K)` of shape, plus a joint turn of ε/r, which is ≤ ε at its lever.
- The concern raised in round 1 that this needs |ρ| ≳ K²ε reads the escalation arm as building. It does not build; it escalates.

**Why position 2 is still out (sure).** It refuses fillets whose loop is right to ulps: |R − r| below about 2e-4·R at ε = 1e-9 and 0.2·R at ε = 1e-12, at any part size, because it reads the session box rather than the scene. It charges for a slide that costs no shape.

**The final state on the point**
- **The centre** is re-posed. ρ is classified once on every circular leg: Negative is the enclosing class and refuses; Zero refuses, since the fillet is the leg's own carrier and its lever is |ρ|; Positive builds, computed as if exact. `LEVER_ULPS`, the least lever, the tripwire literal and `OffsetLeverTooShort` go.
- **The joint** is emitted as today: the foot of P on the carrier, which lies on the carrier to an ulp. The stored loop is within a few ulps of the exact one at every ρ decided nonzero. Measured in round 1: P and the stored arc's radius and tangency are within about 1e-15, while the slide reached 4e-7.
- **Reach** keeps its exact-order sign. The joint lies on the ray from O through P, so the sign of its setback from the corner is the side P lies on of the line through O and the corner. That sign flips only when P is within its own ulps of that line, which is well conditioned. It may be spelled at the centre for one reading; the sign is the same. (sure)
- **Fit, on a circular leg**, reads the centre. Its margin is `min(R, |ρ|)·Δθ`, signed, where Δθ is the angle at O between the joint and the leg's far end. That is the distance between this fillet's centre and the centre of the fillet that ends exactly at the leg's end, at most the run R·Δθ.
- When |ρ| ≥ R it equals today's run R·Δθ bit for bit in meaning, so ordinary fillets are unchanged.
- When |ρ| < R it is the centres' distance, which rounds at the scene's ulp.
- Zero: the arc lands *on the authored anchor*, which becomes the joint, as `end_side_at` already does when it absorbs the anchor.
- Positive: the leftover run is longer than ε·R/|ρ| ≥ ε, so it is never a degenerate segment.
- On a straight leg, fit is unchanged: its joint is P − n·r, which does not slide.
- **The promise**, written in `crates/profile/README.md` beside "The fillet door never mints a joint the verify layer refuses":
- A tangent joint is a point of the loop on both of its curves, within ε.
- Where a fillet hugs a leg, its place along that leg is fixed only to `u·scale·R/|ρ|`.
- No decision reads that place; fit and reach read the centre.
- I also propose one clarifying sentence in DESIGN `[intrinsic.epsilon]` for you to rule on: "where it should be" is a statement about the set of points the model occupies, not about a vertex's place along a smooth joint. I have not written this in; it is yours. (likely)

**Every reader of the joint's place, and what a slide does to it under this state**
- `profile/sugar.rs`:
- `fillet_leg_reach`: decides which side of the corner the joint is on, which is P's side, so as above. Flips only at ulps of the centre.
- `fillet_leg_fit`: re-posed to the centre as above. Flips only at ulps; Zero snaps the joint to the anchor.
- `ArcFilletCandidate.bulge` (`centre_split` of t1, t2, P): the stored arc goes through the slid t2, which is off the fillet circle by `s²|ρ|/(2rR)`, below an ulp. Radius and tangency are unchanged to ulps.
- `DoesNotFit` / `OverrunCandidate` payloads (setbacks, tangents): diagnostics, not decisions. The reported setback carries the slide.
- `path/arc_fillet.rs`:
- `nearest_joint` / `nearest_candidate` rank survivors by total setback. This is a choice among valid fillets, and its own docs already accept that two lanes may pick differently when the setbacks are within enclosure width. The slide widens that within a hairline lens only.
- The `ArcFilletTrims` t1/t2 output: carried into the stored vertices.
- `path.rs`:
- `end_side_at`: absorbs the anchor on a Zero fit. With the re-posed fit it must emit the anchor as the joint, not t2.
- `retrim_first` (the seam fillet) moves the entry vertex to the arc's end, which moves with the slide. That is a place, and nothing decides on it.
- `FilletConstruction`, the editor's drawing of the construction: display only.
- Verify layer (`seg.rs`):
- `joint_tangency` asks carrier identity first, whose margin is about 2|ρ| and definite on a Positive ρ. It then reads the joint's turn, which is about δ/r levered by an arm of at most r, so ulps. Neither is amplified.
- `build_seg`'s flattening read (sagitta of the stored arc): the slide moves the sagitta by about θ·s/4, where θ is the fillet's sweep. That reaches the band only where the sagitta is itself about ε *and* s is about √(εr), i.e. for |ρ| below roughly `u·scale·R/√(εr)`. That is about 1e-10 at ε = 1e-12 in a unit scene: one decade above Kε. In that decade build against refuse of a flattened fillet can differ by frame. This is the one residual, it is unmeasured, and it is about the stored form, which is what is read. (unsure)
- The scene-resolution read depends on magnitude only, so it is unaffected.
- `Profile::validate`:
- Segment degeneracy: the leftover run is longer than ε on a Positive fit, as above.
- Coincidence and self-intersection: the vertex moves along the loop and the loop is unchanged to ulps.
- Downstream:
- Extrude and revolve turn the joint into a G1 seam edge, whose place carries the slide.
- A `ProfileVertexRef` names the joint by structure (PQ4: at a junction or fillet). A dimension or constraint measured *to* that vertex reads the slide. That is the user-visible face of the promise, and it is why the promise has to be written down.

**A body built in two frames:**
- The loops agree to ulps of scale.
- The joints may be up to about `3u·scale·R/|ρ|` apart along their leg.
- The structure (which pieces exist) agrees, except where a centre is within its ulps of a decision boundary, as for any decision. The flattening decade above is the exception.

**Confidence:**
- Re-posed fit is well conditioned and shape-safe: likely.
- Reach's sign equivalence: sure.
- No other decision reads the place: likely.
- The flattening residual's size: unsure.

## For the orchestrator

- **Answered from my own first report:** "the decisions are sound about the stored joint". The others' reports answered it with `[simple.conditioned]`'s "where its result is decided" and with structural equivariance. The rest of my first report stands: re-posing the centre, the Zero refusal on every leg, and rejecting the rounding-reach band.
- **Disagreement with the second report's option B:** its K²ε worry treats the escalation arm as building. Also, its spoke-line form `ρ·sin β` and the third report's `min(R,|ρ|)·Δθ` agree to first order. I prefer the latter because it leaves fits with |ρ| ≥ R exactly as today.
- **Not measured on the crate.** No build was made, and the flattening residual is an estimate. If anything is measured, measure that: hairline-lens corners with |ρ| in [Kε, 1e-10] at ε = 1e-12, comparing the flattening outcome across a translated frame.
- **The `end_side_at` change is required** with the re-posed fit. Today it absorbs the anchor into t2 on the strength of the fit having called them coincident, which is no longer true within ε·R/|ρ|.
- **Not re-checked this round:** `work/profile/offset-circles-centres-are-placed-by-differences-of-squares.md`, which the third report cites; it closes with this answer.
- I made no worktree and no target directory this round, and touched nothing in `/home/user/cad`.
