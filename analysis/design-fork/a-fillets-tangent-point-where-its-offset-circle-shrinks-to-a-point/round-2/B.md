## For Ev

**Recommendation (likely): no decision reads where a tangent joint sits along its leg. This is position 3.** I have moved from position 2, the pose band at the rounding reach, which I leaned toward in round 1.

Terms:
- **ρ** = R − σ·τ·r is a circular leg's offset radius.
- **P** is the fillet centre.
- The **joint** t is P pushed out along its spoke from the leg's centre O to the carrier.
- The **slide** Δ ≈ c·u·scale·R/|ρ| (c of order 10) is how far the stored joint sits from the exact one along the leg.
- The **contact strip** is the stretch around the joint where the fillet circle and the leg's carrier lie within ε of each other. Its length is W = √(8·r·R·ε/|ρ|).

**What moved me (sure on the numbers).**
- The slide always lies deep inside the contact strip. Δ ≤ W whenever |ρ| ≥ c²·u²·scale²·R/(8rε), which is about 1e-30/ε, so it holds for every ρ decided nonzero.
- Example: unit scene, ε = 1e-9, |ρ| just past the band (1e-8). Then Δ ≈ 1e-8 m and W ≈ 0.9 m.
- So the joint's exact place is not something ε can observe. Any point of that strip is a tangent point to within ε, and the slide is a small fraction of the strip.
- Holding the joint to ε would promise more than the shape defines at ε. A pose band that refuses on that basis refuses fillets whose loop is right to ulps: |R − r| below 2e-4·R at ε = 1e-9, and below 0.2·R at ε = 1e-12.

**Is my round-1 argument answered? Yes.** I argued that fit and reach consume the joint's place. "Float rounding" sends a quotient that is singular at a pose to the rounding reach only where "no re-posing removes it". For the decisions, a re-posing does remove it: fit and reach can read the centre, below. The rule then does not apply.

**The final state.**
1. **The centre.** P is placed by `geom_core::Circles` (`radical`, `half_chord`) on arc × arc. On line × arc the half-chord is taken as a product of the decided margin.
2. **The joint.** t is the carrier point on P's spoke, as today. Each circular leg's ρ is classified once:
 - Negative: refused, the fillet would enclose the carrier (today's rule).
 - Zero: refused. Its lever is |ρ|, and a smaller ε decides it in the request's favour.
 - Positive: built.
3. **What is deleted.** `LEVER_ULPS`, `least_lever`, `fillet_offset_lever` with its tripwire, and `OffsetLeverTooShort`.
4. **Fit reads the centre.** Its margin is the leg's run levered by min(1, |ρ|/R). Where |ρ| < R, that is the distance between P and the centre of the same-radius fillet tangent at the anchor. Its error is about that of P (ulps), not R/|ρ| times it.
 - Zero means the fillet tangent exactly at the anchor lies within the band of this one.
 - Positive guarantees a stored run of at least band·R/|ρ|, which is at least the band. So validation's own segment-length read never meets a sub-band run.
5. **Reach reads the centre.** It takes the sign of P's side of the spoke line through the corner: the same angle as today's setback, scaled by |ρ|/R. It still flips only at true ties of the centre, at ulp level.
6. **A Zero fit lands the arc on the authored anchor.** Today the anchor is absorbed into t (`path.rs` `end_side_at`). Under this state the Zero window along the leg is band·R/|ρ|, so absorbing would move an authored point by more than ε.

**Every reader of the joint's place, and what a slide does to it under this state.**

| Reader | What it decides | Today | Under this state |
|---|---|---|---|
| `fillet_leg_fit` (`sugar::arc_fillet_trims`, linear band) | build, overrun, or end at the anchor | Flips whenever the exact run lies within Δ of zero. That is a verdict outside the band changing with an ulp of input or with the frame, against `[placement.frame]`. | Reads the centre; cannot flip outside the band. |
| `fillet_leg_reach` (`prove`, exact order) | corner side or past the corner | Flips within Δ of the corner. | The centre's side of the spoke line; ties only. |
| Zero-fit arm (`end_side_at`; `run_in_end` on the incoming side) | absorbs the anchor into t | — | Lands the arc on the anchor; the anchor stays verbatim. |
| `centre_split` (the fillet arc's bulge) and the leg remainder's arc | the stored arcs | t moves only along P's spoke, so the arc stays within ulps of the fillet circle and the remainder stays on its carrier. | Unaffected. |
| Verify layer (`seg::build_seg`, `seg::joint_tangency`, `Profile::validate`) | joint tangency, flattening, scene resolution, run lengths, simplicity | Tangency at t is set by P, O and t being collinear, which holds to ulps wherever t sits. | Unaffected. Run lengths are covered by point 4. |
| `fillet_select::nearest_joint` (sums of setbacks, read `.lo()`) | which candidate a pair keeps | A selection, not a verdict. Distinct candidates differ by far more than Δ; only true ties are slide-sensitive. | Unchanged. |
| Refusal payloads (`AnchorOutsideTrimmedExtent { setback, available }`, `DoesNotFit`) and `radius_at_anchor` | numbers shown to the user | The reported setback is off by Δ (a diagnostic only). | Should report the fit margin it decided on, or the run as read through the centre. The radius recourse is read at the anchor and is unaffected. |
| Downstream bodies (extrude, revolve, booleans between bodies) | seam edges and vertices | The fillet face and the leg face agree within ε over the whole strip W, so any face-against-face reading there is already in the sliver band, wherever the seam sits. | The slide adds no new undecided reading. |

The `Interval` lane is the one open item. There, t's enclosure is wider by R/|ρ|, so stored-form reads at `Interval` may escalate where `f64` builds. A rim read from the centre would avoid that. Unsure; not measured.

**What the kernel promises of a tangent joint (the text to rule on).**
- A tangent joint lies on both curves to the rounding of its centre. It lies within the stretch where the two curves agree within ε.
- Its place along that stretch is the construction's: the same bits for the same inputs in one frame. Between frames it agrees only to that stretch (at most Δ, measured in the computing frame's own scale).
- No verdict reads that place.
- **Where it is written:** `crates/profile/README.md`, in the fillet sections, which I would change.
- **Where it should be written:** one sentence beside `[intrinsic.epsilon]` in DESIGN, saying that "where it should be" for a point placed inside an ε-contact means anywhere on that contact. It also needs a qualifier in `[placement.frame]`'s "the body up to that rigid map": it is the same body to within ε, with a tangent joint's vertex known only to within its contact.
- Both are ratified text, so this is your call. I have not traced their provenance.

**Two frames (sure on the bound, likely on the downstream claim).**
- The same fillet built in two frames gives loops that agree pointwise to ulps.
- Every verdict outside the sliver band is the same in both.
- The tangent vertices differ by up to Δ along their legs: about 1e-8 m at |ρ| = 1e-8 in a unit scene, much less for an ordinary radius.

**Confidence.**
- The slide lies inside the contact strip: sure.
- Fit and reach read at the centre have no slide-driven flips: likely. Not prototyped in Rust.
- The `Interval`-lane consequence: unsure.

## For the orchestrator

- **Where the three reports now stand.** The first report's position 1 is unsound under `[placement.frame]`. A fit verdict whose exact margin is well outside the band, but within Δ of zero, can change with the computing frame. Its own text concedes the flip. So position 1 is ruled out by ratified text, not merely weaker. My state is the third report's option B, with three additions:
- Reach is re-posed too. The third report left it unchanged; it is an exact-order sign on the same slid joint.
- The contact-strip argument, Δ ≪ W, is the reason the promise is the strip and not ε.
- The refusal payloads' setbacks become the margin they decided on.
- **Not run.** No crate build: nothing was measured in Rust in this round. Round-1 arithmetic (Python against 80-digit truth) stands.
- **Unchecked:**
- Whether persistent naming anywhere keys on a vertex's coordinates. I found no reader of that kind, but I did not search outside `profile` beyond what the table names.
- `[placement.frame]`'s provenance.
- `run_in_end`'s exact Zero-fit handling on the incoming side.
- **The incoming-leg Zero-ρ defect from round 1** (a spoke about band/2 long, in an arbitrary direction) is closed by the Zero refusal on every leg.
- No files were written this round.
